// Языки: язык интерфейса самой Windows, язык перевода при первом запуске и выбор языка
// интерфейса программы (настройка или «Авто»). Подписи меню трея — в tray.rs.
use super::*;

// Язык, на котором показан интерфейс самой Windows. Код языка берётся из младших битов
// идентификатора, который возвращает система (0x19 — русский и так далее).
#[cfg(windows)]
pub(crate) fn system_language() -> &'static str {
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
pub(crate) fn system_language() -> &'static str {
    "en"
}

// Коды языков перевода — те же, что в списке «Язык перевода» (src/data/googleTranslateLanguages.ts).
pub(crate) const TRANSLATION_LANGUAGES: &[&str] = &[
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
pub(crate) fn default_translation_language() -> String {
    translation_language_for(&system_locale_name())
}

pub(crate) fn translation_language_for(locale: &str) -> String {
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
pub(crate) fn system_locale_name() -> String {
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
pub(crate) fn system_locale_name() -> String {
    String::new()
}

// Какой язык интерфейса показывать: выбранный в настройках или язык системы в режиме «Авто».
// Если перевода на этот язык ещё нет, показывается английский.
pub(crate) fn resolve_ui_language(settings: &Settings) -> &'static str {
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

// Язык, на котором окна должны показывать интерфейс. Решение принимается здесь, а не
// в окне, чтобы меню трея и окна всегда совпадали.
#[tauri::command]
pub(crate) fn get_ui_language(state: tauri::State<AppState>) -> &'static str {
    resolve_ui_language(&state.settings.lock().unwrap())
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
