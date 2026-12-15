use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Mutex,
    },
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

// Размер окна карточки-уведомления и отступ от края экрана (в логических пикселях).
// Окно прозрачное и на 12 пикселей больше самой карточки с каждой стороны: там рисуется тень.
const CARD_WIDTH: f64 = 400.0;
// Карточка-слово 148 + поля 24. Повторение на 18 выше: у него сверху полоса «LINGOTAB / ПОВТОРЕНИЕ».
// Это высота, с которой окно создаётся; дальше карточка сама подгоняет окно под содержимое (set_card_layout).
const CARD_HEIGHT: f64 = 172.0;
const CARD_REPETITION_HEIGHT: f64 = 190.0;
// Высота карточки-предложения подстраивается под содержимое: карточка сама сообщает её
// командой set_card_layout. Здесь — высота, с которой окно создаётся, и допустимые границы.
const CARD_SENTENCE_HEIGHT: f64 = 300.0;
const CARD_MIN_HEIGHT: f64 = 140.0;
const CARD_MAX_HEIGHT: f64 = 640.0;
const CARD_MARGIN: f64 = 4.0;

// Настройки программы. Хранятся в файле data\settings.json рядом с программой.
// `default` подставляет значение по умолчанию для полей, которых в файле ещё нет.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    card_interval_minutes: u64,
    card_visible_seconds: u64,
    // Сколько висит карточка-предложение: на ней больше текста, чем на карточке-слове.
    sentence_visible_seconds: u64,
    // Анимация появления карточки: "slide-up", "slide-side", "fade", "pop" или "none".
    card_animation: String,
    hide_after_leave_ms: u64,
    restart_timer_after_reveal: bool,
    // "double", "single" или "none"
    card_click_action: String,
    // Код языка, на который переводятся слова (как в настройке "Translation language" расширения).
    translation_language: String,
    // Откуда берутся значения слов: "auto", "wiktionary" или "dictionaryapi".
    dictionary_source: String,
    // Ключи встроенных списков слов, из которых берутся слова для карточки.
    selected_word_lists: Vec<String>,
    // Имена файлов своих списков (из папки data\lists), из которых тоже берутся слова.
    selected_user_lists: Vec<String>,
    // «Только изучаемые слова»: карточка берёт слова из списка «Изучаю», если он не пуст.
    learning_only: bool,
    // «Повторение выученного»: каждое N-е слово карточки берётся из списка «Выучил». 0 — выключено.
    repetition_frequency: u64,
    // «Примеры использования»: показывать вкладку с предложениями с Tatoeba.
    show_word_examples: bool,
    // Боковое меню главного окна свёрнуто до значков.
    sidebar_collapsed: bool,
    // Язык интерфейса: код языка или "auto" — язык системы.
    ui_language: String,
    // Тема оформления: "dark", "light" или "auto" — как в системе.
    theme: String,
    // Карточка прячет слово или перевод за кнопкой «Показать».
    hide_under_spoiler: bool,
    // Место карточки на экране, выбранное пользователем. Нет значения — правый нижний угол.
    card_position: Option<CardPosition>,
    // Масштаб карточки-уведомления и масштаб главного окна, в процентах.
    card_scale: u32,
    window_scale: u32,
    // Каждая N-я карточка — предложение для тренировки грамматики. 0 — выключено.
    sentence_every: u64,
    // На странице «Предложения» показывать варианты ответа вместо поля ввода.
    sentence_hints: bool,
    // Какой набор предложений используется: "builtin" или имя файла из папки data\packs.
    sentence_pack: String,
    // Сколько раз карточка уже показала подсказку про смахивание (показывается первые 3 раза).
    swipe_hints_shown: u32,
    // Полоска «Повторение» над словом в главном окне. На карточки не влияет.
    repetition_strip: bool,
    // Окно первого запуска уже пройдено. По умолчанию true, чтобы у тех, у кого программа
    // уже стоит (в их файле этого поля нет), окно не появилось; новой установке без файла
    // настроек load_settings ставит false.
    onboarding_done: bool,
    // Голосовые диалоги: ключ Gemini API пользователя. Хранится открытым текстом, как и остальные
    // настройки: программа переносная, ключ никуда, кроме Google, не отправляется.
    gemini_key: String,
    // Голос собеседника (готовый голос Gemini) и сколько реплик пользователя в одном разговоре.
    dialog_voice: String,
    dialog_max_turns: u32,
    // Блоки промта, которые пользователь изменил: ключ блока → текст. Блока нет — действует текст
    // по умолчанию (он зависит от языка интерфейса и живёт в src/dialogs/prompt.ts).
    dialog_prompt: BTreeMap<String, String>,
    // Тема прошлого разговора, чтобы следующая не повторила её подряд.
    dialog_last_topic: String,
}

// Левый верхний угол окна карточки в пикселях экрана.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct CardPosition {
    x: i32,
    y: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            card_interval_minutes: 10,
            card_visible_seconds: 5,
            sentence_visible_seconds: 12,
            card_animation: "slide-up".into(),
            hide_after_leave_ms: 1500,
            restart_timer_after_reveal: true,
            card_click_action: "double".into(),
            translation_language: default_translation_language(),
            dictionary_source: "auto".into(),
            selected_word_lists: ["GMAT", "GRE", "SAT", "TOEFL", "OXFORD_AB", "OXFORD_BC", "LONGMAN"]
                .map(String::from)
                .to_vec(),
            selected_user_lists: Vec::new(),
            learning_only: false,
            repetition_frequency: 0,
            show_word_examples: true,
            sidebar_collapsed: false,
            ui_language: "auto".into(),
            theme: "dark".into(),
            hide_under_spoiler: true,
            card_position: None,
            card_scale: 90,
            window_scale: 100,
            sentence_every: 0,
            sentence_hints: true,
            sentence_pack: "builtin".into(),
            swipe_hints_shown: 0,
            repetition_strip: true,
            onboarding_done: true,
            gemini_key: String::new(),
            dialog_voice: "Kore".into(),
            dialog_max_turns: 8,
            dialog_prompt: BTreeMap::new(),
            dialog_last_topic: String::new(),
        }
    }
}

// Значок в трее: аватар-маскот с плотной обрезкой (только очки и подмигивание), 32×32,
// байты RGBA подряд. Отдельно от иконки программы: обрезка из бокового меню в 16 px трея
// превращается в пятно. Файл собирается из картинки-маскота вместе с иконками (30.11.2026).
const TRAY_ICON: &[u8] = include_bytes!("../icons/tray.rgba");
const TRAY_ICON_SIZE: u32 = 32;

fn tray_icon() -> Image<'static> {
    Image::new(TRAY_ICON, TRAY_ICON_SIZE, TRAY_ICON_SIZE)
}

// Подписи меню трея на каждом языке интерфейса: «Показать карточку», «Открыть LingoTab»,
// «Изменить место карточки», «Сбросить место карточки», «Выход», а также пункт паузы
// в двух состояниях и подсказка значка во время паузы.
// Этот же список определяет, какие языки интерфейса существуют с точки зрения ядра.
// Он должен совпадать с реестром переводов в src/i18n/index.ts: меню трея рисует ядро,
// а не окно, поэтому его подписи живут здесь.
const TRAY_LABELS: &[(&str, [&str; 8])] = &[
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

fn tray_labels(language: &str) -> [&'static str; 8] {
    TRAY_LABELS
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, labels)| *labels)
        .unwrap_or(TRAY_LABELS[0].1)
}

// Язык, на котором показан интерфейс самой Windows. Код языка берётся из младших битов
// идентификатора, который возвращает система (0x19 — русский и так далее).
#[cfg(windows)]
fn system_language() -> &'static str {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x19 => "ru",
        0x22 => "uk",
        0x15 => "pl",
        0x07 => "de",
        0x11 => "ja",
        0x0c => "fr",
        0x0a => "es",
        0x04 => "zh-CN",
        0x39 => "hi",
        0x12 => "ko",
        0x16 => "pt",
        _ => "en",
    }
}

#[cfg(not(windows))]
fn system_language() -> &'static str {
    "en"
}

// Коды языков перевода — те же, что в списке «Язык перевода» (src/data/googleTranslateLanguages.ts).
const TRANSLATION_LANGUAGES: &[&str] = &[
    "af", "sq", "am", "ar", "hy", "az", "eu", "be", "bn", "bs", "bg", "ca",
    "ceb", "ny", "zh-CN", "zh-TW", "co", "hr", "cs", "da", "nl", "en", "eo", "et",
    "tl", "fi", "fr", "fy", "gl", "ka", "de", "el", "gu", "ht", "ha", "haw",
    "iw", "hi", "hmn", "hu", "is", "ig", "id", "ga", "it", "ja", "jw", "kn",
    "kk", "km", "rw", "ko", "ku", "ky", "lo", "la", "lv", "lt", "lb", "mk",
    "mg", "ms", "ml", "mt", "mi", "mr", "mn", "my", "ne", "no", "or", "ps",
    "fa", "pl", "pt", "pa", "ro", "ru", "sm", "gd", "sr", "st", "sn", "sd",
    "si", "sk", "sl", "so", "es", "su", "sw", "sv", "tg", "ta", "tt", "te",
    "th", "tr", "tk", "uk", "ur", "ug", "uz", "vi", "cy", "xh", "yi", "yo",
    "zu",
];

// Язык перевода при первом запуске — язык Windows (решение 30.11.2026), чтобы, например,
// у японца слова сразу переводились на японский. Английская Windows (переводить английский
// на английский бессмысленно) и язык, которого нет среди языков перевода, дают русский,
// как было раньше. Потом пользователь меняет язык в настройках; сохранённый выбор не трогается.
fn default_translation_language() -> String {
    translation_language_for(&system_locale_name())
}

fn translation_language_for(locale: &str) -> String {
    let locale = locale.to_lowercase(); // "ja-jp", "zh-tw", "pt-br"…
    let primary = locale.split('-').next().unwrap_or("");
    // Google называет некоторые языки по-своему.
    let primary = match primary {
        "he" => "iw",
        "nb" | "nn" => "no",
        "fil" => "tl",
        "jv" => "jw",
        other => other,
    };
    let find = |code: &str| TRANSLATION_LANGUAGES.iter().find(|item| item.eq_ignore_ascii_case(code)).copied();
    let found = if primary == "zh" {
        // Традиционное письмо — Тайвань, Гонконг, Макао; иначе упрощённое.
        let traditional = ["tw", "hk", "mo", "hant"].iter().any(|tag| locale.split('-').skip(1).any(|part| part == *tag));
        find(if traditional { "zh-TW" } else { "zh-CN" })
    } else {
        find(&locale).or_else(|| find(primary))
    };
    match found {
        Some(code) if code != "en" => code.into(),
        _ => "ru".into(),
    }
}

// Язык интерфейса Windows в виде имени вроде "ja-JP".
#[cfg(windows)]
fn system_locale_name() -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(locale: u32, name: *mut u16, size: i32, flags: u32) -> i32;
    }
    let mut buffer = [0u16; 85];
    let length = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, buffer.as_mut_ptr(), buffer.len() as i32, 0) };
    if length <= 1 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..(length - 1) as usize])
}

#[cfg(not(windows))]
fn system_locale_name() -> String {
    String::new()
}

// Какой язык интерфейса показывать: выбранный в настройках или язык системы в режиме «Авто».
// Если перевода на этот язык ещё нет, показывается английский.
fn resolve_ui_language(settings: &Settings) -> &'static str {
    let wanted = if settings.ui_language == "auto" {
        system_language()
    } else {
        settings.ui_language.as_str()
    };
    TRAY_LABELS
        .iter()
        .map(|(code, _)| *code)
        .find(|code| *code == wanted)
        .unwrap_or("en")
}

// Пункты меню трея хранятся, чтобы менять их подписи при смене языка интерфейса.
struct TrayItems {
    show: MenuItem<tauri::Wry>,
    open: MenuItem<tauri::Wry>,
    position: MenuItem<tauri::Wry>,
    reset_position: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
    pause: MenuItem<tauri::Wry>,
}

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

// Все данные программы лежат в папке data рядом с исполняемым файлом.
fn data_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("cannot locate the executable");
    exe.with_file_name("data")
}

// Встроенный браузерный движок (WebView2) ведёт собственный служебный профиль. По умолчанию
// он кладёт его в AppData на системном диске; здесь профиль переносится в data\webview,
// чтобы программа ничего не оставляла за пределами своей папки.
// Параметры запуска отключают то, что движок иначе скачивает и хранит «про запас»
// (модуль DRM, фильтры рекламы, распознавание речи — около 60 МБ) и ограничивают его
// сетевой кэш одним мегабайтом. Первая группа параметров — стандартная для Tauri, её нужно сохранять.
// У всех окон программы папка профиля и параметры должны совпадать.
const WEBVIEW_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --disable-component-update --disable-background-networking --disk-cache-size=1048576";

fn with_webview_profile<'a>(
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    builder
        .data_directory(data_dir().join("webview"))
        .additional_browser_args(WEBVIEW_ARGS)
}

// Масштаб из настроек как множитель. Значение удерживается в разумных границах,
// чтобы испорченный файл настроек не сделал окно невидимо мелким или огромным.
fn scale_factor(percent: u32) -> f64 {
    percent.clamp(70, 150) as f64 / 100.0
}

// Масштаб карточки. Меняет и содержимое (увеличение страницы, как Ctrl + «плюс» в браузере),
// и размер самого окна, поэтому вёрстка карточки от масштаба не зависит.
fn card_scale(app: &AppHandle) -> f64 {
    scale_factor(app.state::<AppState>().settings.lock().unwrap().card_scale)
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

// Все изменения файлов данных идут по очереди через этот замок. Карточка и главное окно
// могут менять один и тот же файл одновременно; без очереди они затирали бы записи друг друга.
static DATA_LOCK: Mutex<()> = Mutex::new(());

// Безопасная запись: сначала во временный файл, потом одним действием подменяем настоящий.
// Если программа упадёт посреди записи, прежний файл останется целым.
// Вызывать только под DATA_LOCK.
fn write_file_atomic(path: &Path, text: &str) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

// Если файла нет или он испорчен, программа стартует со значениями по умолчанию.
fn load_settings() -> Settings {
    let path = settings_path();
    if !path.exists() {
        // Первый запуск: файла настроек ещё нет — покажем окно первого запуска.
        return Settings { onboarding_done: false, ..Settings::default() };
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&settings_path(), &text)
}

// История показанных слов (data\history.json): новые сверху, без повторов.
const HISTORY_LIMIT: usize = 10;

fn read_history() -> Vec<String> {
    fs::read_to_string(data_dir().join("history.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_history() -> Vec<String> {
    read_history()
}

// После записи главное окно получает событие history-changed с этим словом: если на странице
// «Изучение слов» ещё нет слова (первый запуск), она показывает слово только что пришедшей карточки.
#[tauri::command]
fn add_to_history(app: AppHandle, word: String) -> Result<(), String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut history = read_history();
    history.retain(|item| *item != word);
    history.insert(0, word.clone());
    history.truncate(HISTORY_LIMIT);
    let text = serde_json::to_string(&history).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("history.json"), &text)?;
    let _ = app.emit("history-changed", word);
    Ok(())
}

// Отметки слов (data\marks.json): «Изучаю», «Выучил» и «Скрытые», как Learning, Learned
// и ignored в расширении. Слово находится не больше чем в одном списке; новые слова в конце.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct WordMarks {
    learning: Vec<String>,
    learned: Vec<String>,
    ignored: Vec<String>,
}

fn read_word_marks() -> WordMarks {
    fs::read_to_string(data_dir().join("marks.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_word_marks() -> WordMarks {
    read_word_marks()
}

// Ставит слову отметку, убирая его из остальных списков; "none" просто убирает отовсюду.
#[tauri::command]
fn set_word_mark(word: String, mark: String) -> Result<WordMarks, String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut marks = read_word_marks();
    for list in [&mut marks.learning, &mut marks.learned, &mut marks.ignored] {
        list.retain(|item| *item != word);
    }
    match mark.as_str() {
        "learning" => marks.learning.push(word),
        "learned" => marks.learned.push(word),
        "ignored" => marks.ignored.push(word),
        "none" => {}
        _ => return Err(format!("unknown mark: {mark}")),
    }
    let text = serde_json::to_string(&marks).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("marks.json"), &text)?;
    Ok(marks)
}

// Добавляет в список сразу много слов (импорт из файла) одной записью на диск.
// Как и одиночная отметка, убирает эти слова из остальных списков.
#[tauri::command]
fn add_word_marks(words: Vec<String>, mark: String) -> Result<WordMarks, String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut marks = read_word_marks();
    let incoming: std::collections::HashSet<&String> = words.iter().collect();
    for list in [&mut marks.learning, &mut marks.learned, &mut marks.ignored] {
        list.retain(|item| !incoming.contains(item));
    }
    let target = match mark.as_str() {
        "learning" => &mut marks.learning,
        "learned" => &mut marks.learned,
        "ignored" => &mut marks.ignored,
        _ => return Err(format!("unknown mark: {mark}")),
    };
    let mut seen = std::collections::HashSet::new();
    for word in &words {
        if seen.insert(word) {
            target.push(word.clone());
        }
    }
    let text = serde_json::to_string(&marks).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("marks.json"), &text)?;
    Ok(marks)
}

// Собственные переводы пользователя (data\own-translations.json): { "слово": "перевод" }.
// То же, что ключ ut в расширении. Сюда попадают переводы из файла, импортированного в «Изучаю».
fn read_own_translations() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("own-translations.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_own_translations() -> serde_json::Map<String, serde_json::Value> {
    read_own_translations()
}

// Перевод из новых записей заменяет уже существующий перевод того же слова.
#[tauri::command]
fn add_own_translations(entries: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut translations = read_own_translations();
    for (word, translation) in entries {
        if translation.is_string() {
            translations.insert(word, translation);
        }
    }
    let text = serde_json::to_string(&translations).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("own-translations.json"), &text)
}

// Задаёт собственный перевод одного слова (правка карандашом). Пустой перевод удаляет запись,
// и слово снова переводится как обычно. Возвращает обновлённые переводы.
#[tauri::command]
fn set_own_translation(
    word: String,
    translation: String,
) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut translations = read_own_translations();
    if translation.is_empty() {
        translations.shift_remove(&word);
    } else {
        translations.insert(word, translation.into());
    }
    let text = serde_json::to_string(&translations).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("own-translations.json"), &text)?;
    Ok(translations)
}

// Собственные примеры пользователя к словам (data\own-examples.json), аналог ключа ue
// в расширении: { "слово": [{ "text": "...", "translation": "..." }] }.
// Если у слова есть свои примеры, они показываются вместо примеров Tatoeba.
fn read_own_examples() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("own-examples.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_own_examples(examples: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let text = serde_json::to_string(examples).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("own-examples.json"), &text)
}

#[tauri::command]
fn get_own_examples() -> serde_json::Map<String, serde_json::Value> {
    read_own_examples()
}

// Задаёт примеры одного слова; пустой список удаляет запись. Возвращает обновлённые примеры.
#[tauri::command]
fn set_own_examples(
    word: String,
    examples: Vec<serde_json::Value>,
) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut all = read_own_examples();
    if examples.is_empty() {
        all.shift_remove(&word);
    } else {
        all.insert(word, examples.into());
    }
    write_own_examples(&all)?;
    Ok(all)
}

// Добавляет примеры сразу для многих слов (импорт из файла); примеры из новых записей
// заменяют уже существующие примеры тех же слов.
#[tauri::command]
fn add_own_examples(entries: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut all = read_own_examples();
    for (word, examples) in entries {
        if examples.as_array().is_some_and(|list| !list.is_empty()) {
            all.insert(word, examples);
        }
    }
    write_own_examples(&all)
}

// Экспорт: спрашивает у пользователя, куда сохранить файл, и записывает его.
// Возвращает false, если окно выбора закрыли без сохранения.
#[tauri::command]
async fn export_text_file(app: AppHandle, default_name: String, text: String) -> Result<bool, String> {
    let Some(target) = app.dialog().file().set_file_name(&default_name).blocking_save_file() else {
        return Ok(false);
    };
    let path = target.into_path().map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

// Кэш переводов (data\translation-cache.json): { "en::ru::слово": "перевод" }.
// Порядок записей сохраняется, поэтому при переполнении удаляются самые старые.
const CACHE_LIMIT: usize = 5000;

fn read_translation_cache() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("translation-cache.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_cached_translation(key: String) -> Option<String> {
    read_translation_cache()
        .get(&key)
        .and_then(|value| value.as_str().map(String::from))
}

// Сохранённые переводы сразу для многих ключей: список слов читает файл кэша один раз,
// а не по разу на каждое слово. В ответе только те ключи, для которых перевод нашёлся.
#[tauri::command]
fn get_cached_translations(keys: Vec<String>) -> serde_json::Map<String, serde_json::Value> {
    let cache = read_translation_cache();
    keys.into_iter()
        .filter_map(|key| cache.get(&key).filter(|value| value.is_string()).map(|value| (key, value.clone())))
        .collect()
}

#[tauri::command]
fn cache_translation(key: String, translation: String) -> Result<(), String> {
    let _guard = DATA_LOCK.lock().unwrap();
    let mut cache = read_translation_cache();
    cache.insert(key, translation.into());
    while cache.len() > CACHE_LIMIT {
        let oldest = cache.keys().next().unwrap().clone();
        cache.shift_remove(&oldest);
    }
    let text = serde_json::to_string(&cache).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("translation-cache.json"), &text)
}

// Сохранённые примеры использования с Tatoeba (data\examples-cache.json):
// { "rus::слово": [{ "text": "...", "translation": "..." }] }. Пустой список тоже хранится —
// он означает «для этого слова ничего не нашлось», чтобы не спрашивать сервис повторно.
const EXAMPLES_CACHE_LIMIT: usize = 3000;

fn read_examples_cache() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("examples-cache.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_cached_examples(key: String) -> Option<serde_json::Value> {
    read_examples_cache().get(&key).filter(|value| value.is_array()).cloned()
}

#[tauri::command]
fn cache_examples(key: String, examples: serde_json::Value) -> Result<(), String> {
    if !examples.is_array() {
        return Err("examples must be a list".into());
    }
    let _guard = DATA_LOCK.lock().unwrap();
    let mut cache = read_examples_cache();
    cache.insert(key, examples);
    while cache.len() > EXAMPLES_CACHE_LIMIT {
        let oldest = cache.keys().next().unwrap().clone();
        cache.shift_remove(&oldest);
    }
    let text = serde_json::to_string(&cache).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("examples-cache.json"), &text)
}

// Сохранённые словарные статьи (значения, транскрипция, ссылка на произношение):
// по одному файлу на слово в папке data\definitions. Слово, открытое один раз,
// дальше показывается без интернета и без повторных запросов к словарям.
const DEFINITIONS_LIMIT: usize = 3000;
const DEFINITION_MAX_BYTES: usize = 200 * 1024;

fn definitions_dir() -> PathBuf {
    data_dir().join("definitions")
}

// None — слово не годится в имя файла, такая статья просто не сохраняется.
// Приставка "w_" нужна, потому что Windows не разрешает файлы с именами вроде con или nul,
// а это обычные английские слова.
fn definition_path(word: &str) -> Option<PathBuf> {
    let is_safe = !word.is_empty()
        && word.len() <= 60
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, ' ' | '-' | '\''));
    is_safe.then(|| definitions_dir().join(format!("w_{word}.json")))
}

#[tauri::command]
fn get_cached_definition(word: String) -> Option<String> {
    fs::read_to_string(definition_path(&word)?).ok()
}

#[tauri::command]
fn cache_definition(word: String, text: String) -> Result<(), String> {
    let Some(path) = definition_path(&word) else {
        return Ok(());
    };
    if text.len() > DEFINITION_MAX_BYTES {
        return Ok(());
    }

    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&path, &text)?;

    // При переполнении удаляем статьи, которые сохранялись раньше всех.
    let mut files: Vec<_> = fs::read_dir(definitions_dir())
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect();
    if files.len() > DEFINITIONS_LIMIT {
        files.sort();
        for (_, old) in &files[..files.len() - DEFINITIONS_LIMIT] {
            let _ = fs::remove_file(old);
        }
    }
    Ok(())
}

// Свои списки слов пользователя: по одному файлу JSON на список в папке data\lists.
// Файл можно импортировать из программы или просто положить в эту папку.
// Файлы больше этого размера не читаются и не принимаются: список слов столько не весит.
const USER_LIST_MAX_BYTES: u64 = 5 * 1024 * 1024;

fn lists_dir() -> PathBuf {
    data_dir().join("lists")
}

// Путь к файлу .json внутри папки. Имя проверяется, чтобы через него нельзя было
// выйти за пределы папки.
fn json_file_in(dir: PathBuf, file_name: &str) -> Result<PathBuf, String> {
    let is_safe = file_name.ends_with(".json")
        && !file_name.contains("..")
        && !file_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']);
    if !is_safe {
        return Err(format!("invalid file name: {file_name}"));
    }
    Ok(dir.join(file_name))
}

fn user_list_path(file_name: &str) -> Result<PathBuf, String> {
    json_file_in(lists_dir(), file_name)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserListFile {
    file_name: String,
    text: String,
}

// Возвращает содержимое всех файлов .json из папки списков; разбирает их интерфейс.
#[tauri::command]
fn list_user_lists() -> Vec<UserListFile> {
    json_files_in(lists_dir())
}

// Содержимое всех файлов .json из папки. Слишком большой файл отдаётся пустым:
// интерфейс покажет его как нечитаемый.
fn json_files_in(dir: PathBuf) -> Vec<UserListFile> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut files: Vec<UserListFile> = entries
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .filter_map(|entry| {
            // Слишком большой файл отдаём пустым: интерфейс покажет его как нечитаемый.
            let too_big = entry.metadata().ok()?.len() > USER_LIST_MAX_BYTES;
            Some(UserListFile {
                file_name: entry.file_name().into_string().ok()?,
                text: if too_big {
                    String::new()
                } else {
                    fs::read_to_string(entry.path()).ok()?
                },
            })
        })
        .collect();
    files.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    files
}

#[tauri::command]
fn save_user_list(file_name: String, text: String) -> Result<(), String> {
    let path = user_list_path(&file_name)?;
    if text.len() as u64 > USER_LIST_MAX_BYTES {
        return Err("list file is too large".into());
    }
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&path, &text)
}

#[tauri::command]
fn delete_user_list(file_name: String) -> Result<(), String> {
    let path = user_list_path(&file_name)?;
    let _guard = DATA_LOCK.lock().unwrap();
    fs::remove_file(path).map_err(|e| e.to_string())
}

// Путь к папке с данными программы — показывается на странице настроек.
#[tauri::command]
fn get_data_folder() -> String {
    data_dir().to_string_lossy().into_owned()
}

// Открывает папку с данными программы в Проводнике.
#[tauri::command]
fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_lists_folder(app: AppHandle) -> Result<(), String> {
    let dir = lists_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

// Свои наборы предложений: по одному файлу JSON на набор в папке data\packs,
// так же, как свои списки слов. Формат — тот же, что у наборов расширения.
fn packs_dir() -> PathBuf {
    data_dir().join("packs")
}

#[tauri::command]
fn list_sentence_packs() -> Vec<UserListFile> {
    json_files_in(packs_dir())
}

#[tauri::command]
fn save_sentence_pack(file_name: String, text: String) -> Result<(), String> {
    let path = json_file_in(packs_dir(), &file_name)?;
    if text.len() as u64 > USER_LIST_MAX_BYTES {
        return Err("pack file is too large".into());
    }
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&path, &text)
}

#[tauri::command]
fn delete_sentence_pack(file_name: String) -> Result<(), String> {
    let path = json_file_in(packs_dir(), &file_name)?;
    let _guard = DATA_LOCK.lock().unwrap();
    fs::remove_file(path).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_packs_folder(app: AppHandle) -> Result<(), String> {
    let dir = packs_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

fn read_sentence_progress() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("sentence-progress.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

// Номер предложения, показанного в наборе последним, без сдвига; None — набор ещё не начинали.
#[tauri::command]
fn current_sentence_index(pack: String) -> Option<u64> {
    read_sentence_progress().get(&pack).and_then(|value| value.as_u64())
}

// Номер следующего предложения в наборе. Предложения идут подряд, как в расширении,
// а после последнего — снова с первого. Позиция своя у каждого набора и общая для
// страницы «Предложения» и карточки (data\sentence-progress.json: { "набор": номер }).
#[tauri::command]
fn next_sentence_index(pack: String, count: u64) -> Result<u64, String> {
    if count == 0 {
        return Ok(0);
    }
    let path = data_dir().join("sentence-progress.json");
    let _guard = DATA_LOCK.lock().unwrap();
    let mut progress = read_sentence_progress();
    let next = match progress.get(&pack).and_then(|value| value.as_u64()) {
        Some(last) => (last + 1) % count,
        None => 0,
    };
    progress.insert(pack, next.into());
    let text = serde_json::to_string(&progress).map_err(|e| e.to_string())?;
    write_file_atomic(&path, &text)?;
    Ok(next)
}

// Язык, на котором окна должны показывать интерфейс. Решение принимается здесь, а не
// в окне, чтобы меню трея и окна всегда совпадали.
#[tauri::command]
fn get_ui_language(state: tauri::State<AppState>) -> &'static str {
    resolve_ui_language(&state.settings.lock().unwrap())
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

// Какой будет следующая карточка: "sentence" (предложение), "repetition" (повторение
// выученного) или "word" (обычное слово). Каждая карточка увеличивает оба счётчика; счётчик
// повторения тот же, что в расширении (useRepetition.ts).
// Если в одну карточку пора и предложение, и повторение, показывается предложение,
// а счётчик повторения не сбрасывается: повторение придёт следующей карточкой.
fn next_card_kind_for(app: &AppHandle) -> &'static str {
    let state = app.state::<AppState>();
    let (sentence_every, repetition_frequency) = {
        let settings = state.settings.lock().unwrap();
        (settings.sentence_every, settings.repetition_frequency)
    };

    let sentence_due = sentence_every > 0 && {
        let mut counter = state.sentence_counter.lock().unwrap();
        *counter += 1;
        let due = *counter >= sentence_every;
        if due {
            *counter = 0;
        }
        due
    };

    let repetition_due = repetition_frequency > 0 && {
        let mut counter = state.repetition_counter.lock().unwrap();
        *counter += 1;
        let due = *counter >= repetition_frequency;
        if due && !sentence_due {
            *counter = 0;
        }
        due
    };

    if sentence_due {
        "sentence"
    } else if repetition_due {
        "repetition"
    } else {
        "word"
    }
}

#[tauri::command]
fn next_card_kind(app: AppHandle) -> &'static str {
    next_card_kind_for(&app)
}

// Высота окна карточки (для масштаба 100%) в зависимости от того, что на ней.
fn card_height(kind: &str) -> f64 {
    match kind {
        "sentence" => CARD_SENTENCE_HEIGHT,
        "repetition" => CARD_REPETITION_HEIGHT,
        _ => CARD_HEIGHT,
    }
}

// Карточка сменила высоту: предложение другой длины, появилось пояснение к ответу или
// карточка вернулась к слову (height = None — обычная высота). Меняем высоту окна и
// пересчитываем место: у угла по умолчанию остаётся на месте нижний край, у выбранного
// пользователем места — верхний, но карточка не выходит за экран.
// height — в пикселях при масштабе 100%, включая поля вокруг карточки.
#[tauri::command]
fn set_card_layout(app: AppHandle, height: Option<f64>) {
    let Some(window) = app.get_webview_window("card") else {
        return;
    };
    let scale = card_scale(&app);
    let height = height
        .map(|value| value.clamp(CARD_MIN_HEIGHT, CARD_MAX_HEIGHT))
        .unwrap_or(CARD_HEIGHT);
    let _ = window.set_size(tauri::LogicalSize::new(CARD_WIDTH * scale, height * scale));
    if let Some((x, y)) = card_logical_position(&app, height) {
        let _ = window.set_position(tauri::LogicalPosition::new(x, y));
    }
}

#[tauri::command]
fn set_settings(
    app: AppHandle,
    state: tauri::State<AppState>,
    tray: tauri::State<TrayItems>,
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
        let [show, open, position, reset_position, quit, ..] = tray_labels(resolve_ui_language(&current));
        let _ = tray.show.set_text(show);
        let _ = tray.open.set_text(open);
        let _ = tray.position.set_text(position);
        let _ = tray.reset_position.set_text(reset_position);
        let _ = tray.quit.set_text(quit);
        drop(current);
        update_pause_look(&app);
    }
    if interval_changed {
        let _ = state.settings_changed.send(());
    }
    Ok(())
}

// Пункт паузы в трее, подсказка и вид значка должны соответствовать текущему состоянию паузы
// и языку интерфейса. Во время паузы значок становится полупрозрачным.
fn update_pause_look(app: &AppHandle) {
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
fn set_pause(app: &AppHandle, paused: bool) {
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
fn get_paused(state: tauri::State<AppState>) -> bool {
    state.paused.load(Ordering::Relaxed)
}

#[tauri::command]
async fn set_paused(app: AppHandle, paused: bool) {
    // Окно карточки закрывается из отдельного потока, как и всё, что трогает окна.
    std::thread::spawn(move || set_pause(&app, paused));
}

// Карточка каждый раз создаётся заново и полностью закрывается после показа:
// пока её нет на экране, встроенный браузер не занимает память.
fn show_card(app: &AppHandle) {
    if app.get_webview_window("card").is_some() {
        return;
    }
    // Вид карточки решается здесь, а не в окне: от него зависит высота окна, и создавать
    // окно сразу нужного размера лучше, чем менять его на глазах у пользователя.
    let kind = next_card_kind_for(app);
    build_card(app, kind);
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

// «Понятно» в окне первого запуска: через секунду (окно успевает закрыться) показывается
// первая карточка, чтобы было видно, о чём шла речь, и отсчёт интервала начинается заново
// с этого момента. Это обычная карточка, а не проверка: счётчики идут как всегда.
#[tauri::command]
fn show_first_card(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        show_card(&app);
        let _ = app.state::<AppState>().settings_changed.send(());
    });
}

// Кнопка «Тест» у анимации появления в настройках: карточка-слово появляется сразу.
// Счётчики предложений и повторения не трогаются — это проверка, а не очередная карточка.
// Если карточка уже на экране, она закрывается, и новая появляется заново, чтобы анимацию было видно.
#[tauri::command]
async fn test_card(app: AppHandle) {
    std::thread::spawn(move || {
        if let Some(card) = app.get_webview_window("card") {
            let _ = card.destroy();
            // Окно закрывается не мгновенно: ждём, пока имя «card» освободится.
            for _ in 0..50 {
                if app.get_webview_window("card").is_none() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        build_card(&app, "word");
    });
}

// Создаёт окно карточки заданного вида: "word", "repetition" или "sentence".
fn build_card(app: &AppHandle, kind: &str) {
    let height = card_height(kind);
    let scale = card_scale(app);
    let url = format!("index.html?kind={kind}");
    let mut builder = WebviewWindowBuilder::new(app, "card", WebviewUrl::App(url.into()))
        .title("LingoTab")
        .inner_size(CARD_WIDTH * scale, height * scale)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // Карточка не должна забирать фокус у программы, в которой работает пользователь.
        .focused(false)
        .focusable(false);

    if let Some((x, y)) = card_logical_position(app, height) {
        builder = builder.position(x, y);
    }

    if let Ok(window) = with_webview_profile(builder).build() {
        let _ = window.set_zoom(scale);
    }
}

// Правый нижний угол рабочей области основного монитора — место карточки по умолчанию.
fn default_card_position(app: &AppHandle, height: f64) -> Option<(f64, f64)> {
    let monitor = app.primary_monitor().ok()??;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let right = (area.position.x as f64 + area.size.width as f64) / scale;
    let bottom = (area.position.y as f64 + area.size.height as f64) / scale;
    let scale = card_scale(app);
    Some((
        right - (CARD_WIDTH + CARD_MARGIN) * scale,
        bottom - (height + CARD_MARGIN) * scale,
    ))
}

// Где показать карточку: в месте, выбранном пользователем, или в углу по умолчанию.
// Сохранённое место используется, только если оно попадает на подключённый монитор:
// иначе после отключения второго экрана карточка появлялась бы за пределами видимого.
// Ограничение: на системах с несколькими мониторами разного масштаба пересчёт
// в логические пиксели может дать небольшое смещение.
fn card_logical_position(app: &AppHandle, card_height: f64) -> Option<(f64, f64)> {
    let saved = app.state::<AppState>().settings.lock().unwrap().card_position;
    if let Some(saved) = saved {
        for monitor in app.available_monitors().unwrap_or_default() {
            let origin = monitor.position();
            let size = monitor.size();
            let inside = saved.x >= origin.x
                && saved.x < origin.x + size.width as i32
                && saved.y >= origin.y
                && saved.y < origin.y + size.height as i32;
            if inside {
                let scale = monitor.scale_factor();
                // Карточка должна помещаться на экране целиком: если её увеличили масштабом
                // или сохранённое место у самого края, сдвигаем её внутрь монитора.
                let card = card_scale(app);
                let width = CARD_WIDTH * card * scale;
                let height = card_height * card * scale;
                // Границы — рабочая область без панели задач, чтобы карточка не ложилась на неё.
                let area = monitor.work_area();
                let (left, top) = (area.position.x as f64, area.position.y as f64);
                let max_x = (left + area.size.width as f64 - width).max(left);
                let max_y = (top + area.size.height as f64 - height).max(top);
                let x = (saved.x as f64).min(max_x);
                let y = (saved.y as f64).min(max_y);
                return Some((x / scale, y / scale));
            }
        }
    }
    default_card_position(app, card_height)
}

// Окно «Место карточки»: та же карточка, но её можно перетащить мышью. В отличие от обычной
// карточки, это окно принимает фокус: пользователь сам его вызвал и работает именно с ним.
fn show_position_card(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("card-position") {
        let _ = window.set_focus();
        return;
    }
    // Обычная карточка мешала бы: закрываем её, если она сейчас на экране.
    if let Some(card) = app.get_webview_window("card") {
        let _ = card.close();
    }

    let scale = card_scale(app);
    let mut builder =
        WebviewWindowBuilder::new(app, "card-position", WebviewUrl::App("index.html".into()))
            .title("LingoTab")
            // Окно выбора места — ровно окно карточки-слова, чтобы место совпадало до пикселя.
            .inner_size(CARD_WIDTH * scale, CARD_HEIGHT * scale)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true);

    if let Some((x, y)) = card_logical_position(app, CARD_HEIGHT) {
        builder = builder.position(x, y);
    }

    if let Ok(window) = with_webview_profile(builder).build() {
        let _ = window.set_zoom(scale);
        let _ = window.set_focus();
    }
}

// Запоминает место карточки (None — сбросить к углу по умолчанию) и сообщает об этом окнам.
fn set_card_position(app: &AppHandle, position: Option<CardPosition>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let updated = {
        let mut settings = state.settings.lock().unwrap();
        settings.card_position = position;
        settings.clone()
    };
    save_settings(&updated)?;
    // Главное окно держит свою копию настроек и должно её обновить.
    let _ = app.emit("settings-changed", ());

    // При сбросе открытые карточки сразу переезжают в угол по умолчанию.
    if position.is_none() {
        for label in ["card", "card-position"] {
            if let Some(window) = app.get_webview_window(label) {
                // Высота открытого окна в логических пикселях при масштабе 100%.
                let height = window
                    .inner_size()
                    .ok()
                    .zip(window.scale_factor().ok())
                    .map(|(size, factor)| size.height as f64 / factor / card_scale(app))
                    .unwrap_or(CARD_HEIGHT);
                if let Some((x, y)) = default_card_position(app, height) {
                    let _ = window.set_position(tauri::LogicalPosition::new(x, y));
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn start_card_positioning(app: AppHandle) {
    show_position_card(&app);
}

#[tauri::command]
fn save_card_position(app: AppHandle, x: i32, y: i32) -> Result<(), String> {
    set_card_position(&app, Some(CardPosition { x, y }))
}

#[tauri::command]
fn reset_card_position(app: AppHandle) -> Result<(), String> {
    set_card_position(&app, None)
}

// Автозапуск вместе с Windows. Ровно одна запись «LingoTab» в разделе реестра Run текущего
// пользователя (без служб, планировщика и ярлыков, права администратора не нужны).
// Источник правды — сам реестр, а не settings.json: так переключатель видит и отключение
// на вкладке «Автозагрузка» Диспетчера задач (Windows хранит его в StartupApproved\Run).
#[cfg(windows)]
mod autostart {
    use std::os::windows::ffi::OsStrExt;

    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NAME: &str = "LingoTab";
    const REG_SZ: u32 = 1;
    const RRF_RT_REG_SZ: u32 = 0x2;
    const RRF_RT_REG_BINARY: u32 = 0x8;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut u8, len: *mut u32) -> i32;
        fn RegSetKeyValueW(key: isize, sub: *const u16, value: *const u16, kind: u32, data: *const u8, len: u32) -> i32;
        fn RegDeleteKeyValueW(key: isize, sub: *const u16, value: *const u16) -> i32;
    }

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect()
    }

    fn read(sub: &str, flags: u32) -> Option<Vec<u8>> {
        let (sub, name) = (wide(sub), wide(NAME));
        let mut len = 0u32;
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut len)
        };
        if status != 0 {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), data.as_mut_ptr(), &mut len)
        };
        (status == 0).then(|| {
            data.truncate(len as usize);
            data
        })
    }

    fn delete(sub: &str) {
        let (sub, name) = (wide(sub), wide(NAME));
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr()) };
    }

    // Команда запуска: путь к программе в кавычках и пометка, что запустила её Windows.
    fn command() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        Ok(format!("\"{}\" --autostart", exe.display()))
    }

    fn write_command() -> Result<(), String> {
        let value = wide(&command()?);
        let (sub, name) = (wide(RUN), wide(NAME));
        let status = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), REG_SZ, value.as_ptr() as *const u8, (value.len() * 2) as u32)
        };
        if status == 0 { Ok(()) } else { Err(format!("registry error {status}")) }
    }

    // Отключено ли в Диспетчере задач: первый байт записи нечётный (обычно 03 — выкл., 02 — вкл.).
    fn disabled_in_task_manager() -> bool {
        read(APPROVED, RRF_RT_REG_BINARY).is_some_and(|data| data.first().is_some_and(|byte| byte & 1 == 1))
    }

    pub fn is_enabled() -> bool {
        read(RUN, RRF_RT_REG_SZ).is_some() && !disabled_in_task_manager()
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        // Запрет из Диспетчера задач снимается в обоих случаях: при включении он бы мешал,
        // при выключении записи о программе в реестре не должно остаться вовсе.
        delete(APPROVED);
        if enabled { write_command() } else {
            delete(RUN);
            Ok(())
        }
    }

    // Программа переносная: если папку переложили, запись обновляется на новый путь.
    // Ничего не создаёт, если автозапуск выключен.
    pub fn refresh_path() {
        let Some(data) = read(RUN, RRF_RT_REG_SZ) else { return };
        let stored: Vec<u16> = data.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).take_while(|&c| c != 0).collect();
        if command().is_ok_and(|current| String::from_utf16_lossy(&stored) != current) {
            let _ = write_command();
        }
    }
}

#[cfg(not(windows))]
mod autostart {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set(_enabled: bool) -> Result<(), String> {
        Err("autostart is only supported on Windows".into())
    }
    pub fn refresh_path() {}
}

#[tauri::command]
fn get_autostart() -> bool {
    autostart::is_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<(), String> {
    autostart::set(enabled)
}

// Спрашивает у Windows, можно ли сейчас показывать уведомления. «Нельзя» — это
// полноэкранная игра или видео, режим презентации, заблокированный экран, фокусировка Windows 11.
#[cfg(windows)]
fn user_is_busy() -> bool {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }
    const QUNS_ACCEPTS_NOTIFICATIONS: i32 = 5;

    let mut state = 0;
    let succeeded = unsafe { SHQueryUserNotificationState(&mut state) } == 0;
    (succeeded && state != QUNS_ACCEPTS_NOTIFICATIONS) || focus_session_active()
}

// Включена ли фокусировка Windows 11 («Часы» → «Фокусировка»). Старый вопрос выше её не видит.
// На Windows, где такой функции нет, ответ — «нет».
#[cfg(windows)]
fn focus_session_active() -> bool {
    use windows::UI::Shell::FocusSessionManager;
    FocusSessionManager::IsSupported().unwrap_or(false)
        && FocusSessionManager::GetDefault().and_then(|manager| manager.IsFocusActive()).unwrap_or(false)
}

#[cfg(not(windows))]
fn user_is_busy() -> bool {
    false
}

// Открывает главное окно на переданном слове (слово приходит уже закодированным для адреса).
fn open_main_window(app: &AppHandle, word: &str) {
    let query = format!("word={word}");
    open_main_with(app, &query, "show-word", &query);
}

// Открывает главное окно на странице («sentences» — страница «Предложения»).
fn open_main_page(app: &AppHandle, page: &str) {
    open_main_with(app, &format!("page={page}"), "show-page", page);
}

// Если главное окно уже открыто, ему отправляется событие; иначе оно создаётся с параметром в адресе.
fn open_main_with(app: &AppHandle, query: &str, event: &str, payload: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit(event, payload);
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }

    let url = format!("index.html?{query}");
    // Тема окна задаётся ещё при создании, чтобы системные части окна (тень, меню окна по Alt+Space)
    // сразу были в цвет программы. None — как в системе.
    let theme = match app.state::<AppState>().settings.lock().unwrap().theme.as_str() {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    };
    // Системной рамки нет: заголовок и кнопки «свернуть / развернуть / закрыть» рисует сама
    // программа в верхней полосе (MainView.vue). Растягивать окно за края по-прежнему можно.
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(url.into()))
        .title("LingoTab")
        .theme(theme)
        .decorations(false)
        .inner_size(1040.0, 720.0)
        .min_inner_size(720.0, 520.0);
    if let Ok(window) = with_webview_profile(builder).build() {
        let window_scale = app.state::<AppState>().settings.lock().unwrap().window_scale;
        let _ = window.set_zoom(scale_factor(window_scale));
        // Карточка не забирает фокус, поэтому Windows не считает программу активной
        // и открывает новое окно позади остальных. Выводим его вперёд явно.
        let _ = window.set_focus();
    }
}

#[tauri::command]
async fn open_main(app: AppHandle, word: String, spoiler: Option<String>) {
    // Карточка сообщает, что у неё сейчас спрятано под спойлером: страница слова повторит это.
    // Принимаются только два известных значения, всё остальное значит «ничего не прятать».
    let query = match spoiler.as_deref() {
        Some(mode @ ("word" | "translation")) => format!("word={word}&spoiler={mode}"),
        _ => format!("word={word}"),
    };
    open_main_with(&app, &query, "show-word", &query);
}

#[tauri::command]
async fn open_sentences(app: AppHandle) {
    open_main_page(&app, "sentences");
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
            open_main,
            get_ui_language,
            get_settings,
            show_first_card,
            set_settings,
            next_card_kind,
            set_card_layout,
            list_sentence_packs,
            save_sentence_pack,
            delete_sentence_pack,
            open_packs_folder,
            next_sentence_index,
            current_sentence_index,
            open_sentences,
            get_history,
            add_to_history,
            get_word_marks,
            set_word_mark,
            add_word_marks,
            get_own_translations,
            add_own_translations,
            set_own_translation,
            get_own_examples,
            set_own_examples,
            add_own_examples,
            export_text_file,
            get_cached_translation,
            get_cached_translations,
            cache_translation,
            get_cached_examples,
            cache_examples,
            get_cached_definition,
            cache_definition,
            list_user_lists,
            save_user_list,
            delete_user_list,
            start_card_positioning,
            test_card,
            mark_swipe_hint_shown,
            get_autostart,
            set_autostart,
            get_paused,
            set_paused,
            save_card_position,
            reset_card_position,
            open_lists_folder,
            get_data_folder,
            open_data_folder
        ])
        .setup(|app| {
            let (settings_changed, settings_changed_rx) = mpsc::channel();
            let loaded_settings = load_settings();
            let [show_label, open_label, position_label, reset_position_label, quit_label, pause_label, ..] =
                tray_labels(resolve_ui_language(&loaded_settings));
            app.manage(AppState {
                settings: Mutex::new(loaded_settings),
                settings_changed,
                repetition_counter: Mutex::new(0),
                sentence_counter: Mutex::new(0),
                paused: AtomicBool::new(false),
            });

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
            // Первая карточка всегда приходит через обычный интервал, а не сразу: при автозапуске
            // не мешает, пока система загружается, а при ручном запуске на экране уже окно со словом
            // (решение 30.11.2026; раньше при ручном запуске карточка появлялась сразу).
            let mut skip_next = true;
            std::thread::spawn(move || loop {
                // Пропущенная карточка не догоняется: следующая придёт по расписанию.
                // На паузе карточки по расписанию не показываются (вручную из трея — показываются).
                let paused = handle.state::<AppState>().paused.load(Ordering::Relaxed);
                if !skip_next && !paused && !user_is_busy() {
                    show_card(&handle);
                }
                skip_next = false;
                // Ждём интервал из настроек. Если частоту поменяли, ждём заново с новым значением.
                loop {
                    let minutes = handle
                        .state::<AppState>()
                        .settings
                        .lock()
                        .unwrap()
                        .card_interval_minutes
                        .max(1);
                    if settings_changed_rx
                        .recv_timeout(Duration::from_secs(minutes * 60))
                        .is_err()
                    {
                        break;
                    }
                }
            });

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

#[cfg(test)]
mod tests {
    use super::translation_language_for as tl;

    #[test]
    fn translation_language_follows_windows() {
        assert_eq!(tl("ja-JP"), "ja");
        assert_eq!(tl("uk-UA"), "uk");
        assert_eq!(tl("pt-BR"), "pt");
        assert_eq!(tl("zh-CN"), "zh-CN");
        assert_eq!(tl("zh-TW"), "zh-TW");
        assert_eq!(tl("zh-Hant-HK"), "zh-TW");
        assert_eq!(tl("he-IL"), "iw");
        assert_eq!(tl("nb-NO"), "no");
        assert_eq!(tl("de-DE"), "de");
        // Английская Windows, неизвестный язык и сбой определения дают русский.
        assert_eq!(tl("en-US"), "ru");
        assert_eq!(tl("en-GB"), "ru");
        assert_eq!(tl("xx-YY"), "ru");
        assert_eq!(tl(""), "ru");
    }
}
