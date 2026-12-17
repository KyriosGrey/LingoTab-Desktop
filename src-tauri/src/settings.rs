// Настройки программы: что в них хранится, значения по умолчанию, чтение и запись data\settings.json.
// Описание должно совпадать с src/settings.ts в интерфейсе.
use std::{collections::BTreeMap, fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::data::{data_dir, write_file_atomic, DATA_LOCK};
use crate::language::default_translation_language;

// Настройки программы. Хранятся в файле data\settings.json рядом с программой.
// `default` подставляет значение по умолчанию для полей, которых в файле ещё нет.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Settings {
    pub(crate) card_interval_minutes: u64,
    pub(crate) card_visible_seconds: u64,
    // Сколько висит карточка-предложение: на ней больше текста, чем на карточке-слове.
    pub(crate) sentence_visible_seconds: u64,
    // Анимация появления карточки: "slide-up", "slide-side", "fade", "pop" или "none".
    pub(crate) card_animation: String,
    pub(crate) hide_after_leave_ms: u64,
    pub(crate) restart_timer_after_reveal: bool,
    // "double", "single" или "none"
    pub(crate) card_click_action: String,
    // Код языка, на который переводятся слова (как в настройке "Translation language" расширения).
    pub(crate) translation_language: String,
    // Откуда берутся значения слов: "auto", "wiktionary" или "dictionaryapi".
    pub(crate) dictionary_source: String,
    // Ключи встроенных списков слов, из которых берутся слова для карточки.
    pub(crate) selected_word_lists: Vec<String>,
    // Имена файлов своих списков (из папки data\lists), из которых тоже берутся слова.
    pub(crate) selected_user_lists: Vec<String>,
    // «Только изучаемые слова»: карточка берёт слова из списка «Изучаю», если он не пуст.
    pub(crate) learning_only: bool,
    // «Повторение выученного»: каждое N-е слово карточки берётся из списка «Выучил». 0 — выключено.
    pub(crate) repetition_frequency: u64,
    // «Примеры использования»: показывать вкладку с предложениями с Tatoeba.
    pub(crate) show_word_examples: bool,
    // Боковое меню главного окна свёрнуто до значков.
    pub(crate) sidebar_collapsed: bool,
    // Язык интерфейса: код языка или "auto" — язык системы.
    pub(crate) ui_language: String,
    // Тема оформления: "dark", "light" или "auto" — как в системе.
    pub(crate) theme: String,
    // Карточка прячет слово или перевод за кнопкой «Показать».
    pub(crate) hide_under_spoiler: bool,
    // Место карточки на экране, выбранное пользователем. Нет значения — правый нижний угол.
    pub(crate) card_position: Option<CardPosition>,
    // Масштаб карточки-уведомления и масштаб главного окна, в процентах.
    pub(crate) card_scale: u32,
    pub(crate) window_scale: u32,
    // Каждая N-я карточка — предложение для тренировки грамматики. 0 — выключено.
    pub(crate) sentence_every: u64,
    // На странице «Предложения» показывать варианты ответа вместо поля ввода.
    pub(crate) sentence_hints: bool,
    // Какой набор предложений используется: "builtin" или имя файла из папки data\packs.
    pub(crate) sentence_pack: String,
    // Сколько раз карточка уже показала подсказку про смахивание (показывается первые 3 раза).
    pub(crate) swipe_hints_shown: u32,
    // Полоска «Повторение» над словом в главном окне. На карточки не влияет.
    pub(crate) repetition_strip: bool,
    // Окно первого запуска уже пройдено. По умолчанию true, чтобы у тех, у кого программа
    // уже стоит (в их файле этого поля нет), окно не появилось; новой установке без файла
    // настроек load_settings ставит false.
    pub(crate) onboarding_done: bool,
    // Голосовые диалоги: ключ Gemini API пользователя. Хранится открытым текстом, как и остальные
    // настройки: программа переносная, ключ никуда, кроме Google, не отправляется.
    pub(crate) gemini_key: String,
    // Голос собеседника (готовый голос Gemini) и сколько реплик пользователя в одном разговоре.
    pub(crate) dialog_voice: String,
    pub(crate) dialog_max_turns: u32,
    // Блоки промта, которые пользователь изменил: ключ блока → текст. Блока нет — действует текст
    // по умолчанию (он зависит от языка интерфейса и живёт в src/dialogs/prompt.ts).
    pub(crate) dialog_prompt: BTreeMap<String, String>,
    // Тема прошлого разговора, чтобы следующая не повторила её подряд.
    pub(crate) dialog_last_topic: String,
}

// Левый верхний угол окна карточки в пикселях экрана.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct CardPosition {
    pub(crate) x: i32,
    pub(crate) y: i32,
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

pub(crate) fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

// Если файла нет или он испорчен, программа стартует со значениями по умолчанию.
pub(crate) fn load_settings() -> Settings {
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

pub(crate) fn save_settings(settings: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&settings_path(), &text)
}
