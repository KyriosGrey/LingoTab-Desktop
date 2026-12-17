use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Mutex,
    },
    time::Duration,
};

use tauri::{AppHandle, Emitter, Manager, RunEvent};

mod app_windows;
mod autostart;
mod busy;
mod data;
mod language;
mod schedule;
mod settings;
mod tray;

use app_windows::*;
use busy::*;
use data::*;
use language::*;
use schedule::*;
use settings::*;
use tray::*;

struct AppState {
    settings: Mutex<Settings>,
    // Сигнал таймеру карточки: частота показа изменилась, отсчёт нужно начать заново.
    settings_changed: mpsc::Sender<()>,
    // Сколько слов показано с последнего повторения. Живёт только в памяти:
    // после перезапуска программы отсчёт просто начинается заново.
    repetition_counter: Mutex<u64>,
    // Сколько карточек показано с последней карточки-предложения. Тоже только в памяти.
    sentence_counter: Mutex<u64>,
    // Пауза: карточки по расписанию не появляются. Без таймера — снимается вручную
    // или перезапуском программы, поэтому хранится только в памяти.
    paused: AtomicBool,
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(
    app: AppHandle,
    state: tauri::State<AppState>,
    settings: Settings,
) -> Result<(), String> {
    save_settings(&settings)?;
    let mut current = state.settings.lock().unwrap();
    if current.sentence_every != settings.sentence_every {
        *state.sentence_counter.lock().unwrap() = 0;
    }
    let interval_changed = current.card_interval_minutes != settings.card_interval_minutes;
    if current.repetition_frequency != settings.repetition_frequency {
        *state.repetition_counter.lock().unwrap() = 0;
    }
    let language_changed = current.ui_language != settings.ui_language;
    let window_scale_changed = current.window_scale != settings.window_scale;
    *current = settings;
    if window_scale_changed {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.set_zoom(scale_factor(current.window_scale));
        }
    }
    if language_changed {
        drop(current);
        relabel_tray(&app);
    }
    if interval_changed {
        let _ = state.settings_changed.send(());
    }
    Ok(())
}

// Карточка показала подсказку про смахивание. Счётчик меняет ядро, а не окно карточки:
// иначе карточка записала бы свою, возможно устаревшую, копию всех настроек.
#[tauri::command]
fn mark_swipe_hint_shown(app: AppHandle, state: tauri::State<AppState>) -> Result<(), String> {
    let mut settings = state.settings.lock().unwrap();
    settings.swipe_hints_shown = settings.swipe_hints_shown.saturating_add(1);
    save_settings(&settings)?;
    drop(settings);
    // Главное окно перечитывает настройки, чтобы не затереть счётчик своей копией.
    let _ = app.emit("settings-changed", ());
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Программа работает в одном экземпляре. Повторный запуск не создаёт второй значок
        // в трее и второй таймер, а открывает главное окно уже работающей программы.
        // Если при запуске передано слово (lingotab-desktop.exe threshold), окно откроется на нём.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // Повторный запуск от Windows при уже работающей программе ничего не открывает.
            if args.iter().any(|arg| arg == "--autostart") {
                return;
            }
            let word = args
                .get(1)
                .filter(|arg| arg.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
                .cloned()
                .unwrap_or_default();
            let app = app.clone();
            std::thread::spawn(move || open_main_window(&app, &word));
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_windows::open_main,
            language::get_ui_language,
            get_settings,
            schedule::show_first_card,
            set_settings,
            schedule::next_card_kind,
            app_windows::set_card_layout,
            data::list_sentence_packs,
            data::save_sentence_pack,
            data::delete_sentence_pack,
            data::open_packs_folder,
            data::next_sentence_index,
            data::current_sentence_index,
            app_windows::open_sentences,
            data::get_history,
            data::add_to_history,
            data::get_word_marks,
            data::set_word_mark,
            data::add_word_marks,
            data::get_own_translations,
            data::add_own_translations,
            data::set_own_translation,
            data::get_own_examples,
            data::set_own_examples,
            data::add_own_examples,
            data::export_text_file,
            data::get_cached_translation,
            data::get_cached_translations,
            data::cache_translation,
            data::get_cached_examples,
            data::cache_examples,
            data::get_cached_definition,
            data::cache_definition,
            data::list_user_lists,
            data::save_user_list,
            data::delete_user_list,
            app_windows::start_card_positioning,
            app_windows::test_card,
            mark_swipe_hint_shown,
            autostart::get_autostart,
            autostart::set_autostart,
            tray::get_paused,
            tray::set_paused,
            app_windows::save_card_position,
            app_windows::reset_card_position,
            data::open_lists_folder,
            data::get_data_folder,
            data::open_data_folder
        ])
        .setup(|app| {
            let (settings_changed, settings_changed_rx) = mpsc::channel();
            let loaded_settings = load_settings();
            app.manage(AppState {
                settings: Mutex::new(loaded_settings),
                settings_changed,
                repetition_counter: Mutex::new(0),
                sentence_counter: Mutex::new(0),
                paused: AtomicBool::new(false),
            });

            build_tray(app)?;

            autostart::refresh_path();

            let handle = app.handle().clone();
            // Ручной запуск (двойной клик по exe) открывает главное окно, чтобы было видно, что
            // программа запустилась: одна карточка в углу и значок в трее легко не заметить.
            // Запуск вместе с Windows окно не открывает — программа тихо ждёт в трее.
            // Если при запуске передано слово, окно откроется на нём (как при повторном запуске).
            let autostart = std::env::args().any(|arg| arg == "--autostart");
            if !autostart {
                let word = std::env::args()
                    .nth(1)
                    .filter(|arg| arg.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
                    .unwrap_or_default();
                let app = handle.clone();
                std::thread::spawn(move || open_main_window(&app, &word));
            }
            start_card_timer(handle, settings_changed_rx);

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            // Программа живёт в трее: закрытие последнего окна не должно её завершать.
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
