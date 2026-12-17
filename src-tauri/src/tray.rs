// Значок в трее: картинка, меню и его подписи на всех языках интерфейса, пауза карточек.
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

use super::*;

// Значок в трее: аватар-маскот с плотной обрезкой (только очки и подмигивание), 32×32,
// байты RGBA подряд. Отдельно от иконки программы: обрезка из бокового меню в 16 px трея
// превращается в пятно. Файл собирается из картинки-маскота вместе с иконками (30.11.2026).
pub(crate) const TRAY_ICON: &[u8] = include_bytes!("../icons/tray.rgba");
pub(crate) const TRAY_ICON_SIZE: u32 = 32;

pub(crate) fn tray_icon() -> Image<'static> {
    Image::new(TRAY_ICON, TRAY_ICON_SIZE, TRAY_ICON_SIZE)
}

// Подписи меню трея на каждом языке интерфейса: «Показать карточку», «Открыть LingoTab»,
// «Изменить место карточки», «Сбросить место карточки», «Выход», а также пункт паузы
// в двух состояниях и подсказка значка во время паузы.
// Этот же список определяет, какие языки интерфейса существуют с точки зрения ядра.
// Он должен совпадать с реестром переводов в src/i18n/index.ts: меню трея рисует ядро,
// а не окно, поэтому его подписи живут здесь.
pub(crate) const TRAY_LABELS: &[(&str, [&str; 8])] = &[
    (
        "en",
        [
            "Show card",
            "Open LingoTab",
            "Change card position",
            "Reset card position",
            "Quit",
            "Pause cards",
            "Resume cards",
            "LingoTab — paused",
        ],
    ),
    (
        "ru",
        [
            "Показать карточку",
            "Открыть LingoTab",
            "Изменить место карточки",
            "Сбросить место карточки",
            "Выход",
            "Поставить карточки на паузу",
            "Снять с паузы",
            "LingoTab — на паузе",
        ],
    ),
    (
        "uk",
        [
            "Показати картку",
            "Відкрити LingoTab",
            "Змінити місце картки",
            "Скинути місце картки",
            "Вихід",
            "Поставити картки на паузу",
            "Зняти з паузи",
            "LingoTab — на паузі",
        ],
    ),
    (
        "pl",
        [
            "Pokaż kartę",
            "Otwórz LingoTab",
            "Zmień położenie karty",
            "Resetuj położenie karty",
            "Zakończ",
            "Wstrzymaj karty",
            "Wznów karty",
            "LingoTab — wstrzymano",
        ],
    ),
    (
        "de",
        [
            "Karte anzeigen",
            "LingoTab öffnen",
            "Kartenposition ändern",
            "Kartenposition zurücksetzen",
            "Beenden",
            "Karten pausieren",
            "Karten fortsetzen",
            "LingoTab — pausiert",
        ],
    ),
    (
        "fr",
        [
            "Afficher la carte",
            "Ouvrir LingoTab",
            "Changer la position de la carte",
            "Réinitialiser la position de la carte",
            "Quitter",
            "Mettre les cartes en pause",
            "Reprendre les cartes",
            "LingoTab — en pause",
        ],
    ),
    (
        "es",
        [
            "Mostrar tarjeta",
            "Abrir LingoTab",
            "Cambiar posición de la tarjeta",
            "Restablecer posición de la tarjeta",
            "Salir",
            "Pausar tarjetas",
            "Reanudar tarjetas",
            "LingoTab — en pausa",
        ],
    ),
    (
        "pt",
        [
            "Mostrar cartão",
            "Abrir o LingoTab",
            "Mudar posição do cartão",
            "Redefinir posição do cartão",
            "Sair",
            "Pausar cartões",
            "Retomar cartões",
            "LingoTab — em pausa",
        ],
    ),
    (
        "ja",
        [
            "カードを表示",
            "LingoTab を開く",
            "カードの位置を変更",
            "カードの位置をリセット",
            "終了",
            "カードを一時停止",
            "カードを再開",
            "LingoTab — 一時停止中",
        ],
    ),
    (
        "zh-CN",
        [
            "显示卡片",
            "打开 LingoTab",
            "更改卡片位置",
            "重置卡片位置",
            "退出",
            "暂停卡片",
            "恢复卡片",
            "LingoTab — 已暂停",
        ],
    ),
    (
        "ko",
        [
            "카드 표시",
            "LingoTab 열기",
            "카드 위치 변경",
            "카드 위치 초기화",
            "종료",
            "카드 일시 중지",
            "카드 다시 시작",
            "LingoTab — 일시 중지됨",
        ],
    ),
    (
        "hi",
        [
            "कार्ड दिखाएँ",
            "LingoTab खोलें",
            "कार्ड की जगह बदलें",
            "कार्ड की जगह रीसेट करें",
            "बंद करें",
            "कार्ड रोकें",
            "कार्ड फिर से शुरू करें",
            "LingoTab — रुका हुआ",
        ],
    ),
];

pub(crate) fn tray_labels(language: &str) -> [&'static str; 8] {
    TRAY_LABELS
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, labels)| *labels)
        .unwrap_or(TRAY_LABELS[0].1)
}

// Пункты меню трея хранятся, чтобы менять их подписи при смене языка интерфейса.
pub(crate) struct TrayItems {
    show: MenuItem<tauri::Wry>,
    open: MenuItem<tauri::Wry>,
    position: MenuItem<tauri::Wry>,
    reset_position: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
    pause: MenuItem<tauri::Wry>,
}

// Создаёт значок в трее и его меню. Подписи — на текущем языке интерфейса.
pub(crate) fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let [show_label, open_label, position_label, reset_position_label, quit_label, pause_label, ..] =
        tray_labels(resolve_ui_language(&app.state::<AppState>().settings.lock().unwrap()));
    let show = MenuItem::with_id(app, "show", show_label, true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", open_label, true, None::<&str>)?;
    let position = MenuItem::with_id(app, "position", position_label, true, None::<&str>)?;
    let reset_position =
        MenuItem::with_id(app, "reset_position", reset_position_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", pause_label, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &pause, &open, &position, &reset_position, &quit])?;
    app.manage(TrayItems {
        show: show.clone(),
        open: open.clone(),
        position: position.clone(),
        reset_position: reset_position.clone(),
        quit: quit.clone(),
        pause: pause.clone(),
    });

    TrayIconBuilder::with_id("main")
        .icon(tray_icon())
        .tooltip("LingoTab")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            // Окно нельзя создавать прямо в обработчике меню (на Windows это зависает),
            // поэтому создаём его в отдельном потоке.
            "show" => {
                let app = app.clone();
                std::thread::spawn(move || show_card(&app));
            }
            "open" => {
                let app = app.clone();
                std::thread::spawn(move || open_main_window(&app, ""));
            }
            "position" => {
                let app = app.clone();
                std::thread::spawn(move || show_position_card(&app));
            }
            "reset_position" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let _ = set_card_position(&app, None);
                });
            }
            "pause" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let paused = app.state::<AppState>().paused.load(Ordering::Relaxed);
                    set_pause(&app, !paused);
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

// Язык интерфейса сменился: переписываем подписи меню и подсказку значка.
pub(crate) fn relabel_tray(app: &AppHandle) {
    let tray = app.state::<TrayItems>();
    let [show, open, position, reset_position, quit, ..] =
        tray_labels(resolve_ui_language(&app.state::<AppState>().settings.lock().unwrap()));
    let _ = tray.show.set_text(show);
    let _ = tray.open.set_text(open);
    let _ = tray.position.set_text(position);
    let _ = tray.reset_position.set_text(reset_position);
    let _ = tray.quit.set_text(quit);
    update_pause_look(app);
}

// Пункт паузы в трее, подсказка и вид значка должны соответствовать текущему состоянию паузы
// и языку интерфейса. Во время паузы значок становится полупрозрачным.
pub(crate) fn update_pause_look(app: &AppHandle) {
    let paused = app.state::<AppState>().paused.load(Ordering::Relaxed);
    let language = resolve_ui_language(&app.state::<AppState>().settings.lock().unwrap());
    let [.., pause_label, resume_label, paused_tooltip] = tray_labels(language);
    let _ = app
        .state::<TrayItems>()
        .pause
        .set_text(if paused { resume_label } else { pause_label });
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(if paused { paused_tooltip } else { "LingoTab" }));
        let icon = if paused {
            // Та же картинка, только каждая точка вдвое прозрачнее.
            let mut rgba = TRAY_ICON.to_vec();
            for pixel in rgba.chunks_mut(4) {
                pixel[3] /= 2;
            }
            Image::new_owned(rgba, TRAY_ICON_SIZE, TRAY_ICON_SIZE)
        } else {
            tray_icon()
        };
        let _ = tray.set_icon(Some(icon));
    }
}

// Ставит карточки на паузу или снимает с неё. Карточка, которая сейчас на экране, закрывается:
// чаще всего паузу ставят как раз потому, что карточка появилась не вовремя.
pub(crate) fn set_pause(app: &AppHandle, paused: bool) {
    app.state::<AppState>().paused.store(paused, Ordering::Relaxed);
    if paused {
        if let Some(card) = app.get_webview_window("card") {
            let _ = card.destroy();
        }
    }
    update_pause_look(app);
    // Главное окно показывает или прячет плашку «Карточки на паузе».
    let _ = app.emit("pause-changed", paused);
}

#[tauri::command]
pub(crate) fn get_paused(state: tauri::State<AppState>) -> bool {
    state.paused.load(Ordering::Relaxed)
}

#[tauri::command]
pub(crate) async fn set_paused(app: AppHandle, paused: bool) {
    // Окно карточки закрывается из отдельного потока, как и всё, что трогает окна.
    std::thread::spawn(move || set_pause(&app, paused));
}
