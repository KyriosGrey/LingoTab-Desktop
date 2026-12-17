// Файлы данных в папке data рядом с программой: история, отметки слов, свои переводы и примеры,
// кэши переводов, примеров и значений, свои списки слов и наборы предложений, позиция в наборах.
// Здесь же общий замок записи и безопасная запись файла. Настройки — в settings.rs.
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

// Все данные программы лежат в папке data рядом с исполняемым файлом.
pub(crate) fn data_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("cannot locate the executable");
    exe.with_file_name("data")
}

// Все изменения файлов данных идут по очереди через этот замок. Карточка и главное окно
// могут менять один и тот же файл одновременно; без очереди они затирали бы записи друг друга.
pub(crate) static DATA_LOCK: Mutex<()> = Mutex::new(());

// Безопасная запись: сначала во временный файл, потом одним действием подменяем настоящий.
// Если программа упадёт посреди записи, прежний файл останется целым.
// Вызывать только под DATA_LOCK.
pub(crate) fn write_file_atomic(path: &Path, text: &str) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

// История показанных слов (data\history.json): новые сверху, без повторов.
pub(crate) const HISTORY_LIMIT: usize = 10;

pub(crate) fn read_history() -> Vec<String> {
    fs::read_to_string(data_dir().join("history.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn get_history() -> Vec<String> {
    read_history()
}

// После записи главное окно получает событие history-changed с этим словом: если на странице
// «Изучение слов» ещё нет слова (первый запуск), она показывает слово только что пришедшей карточки.
#[tauri::command]
pub(crate) fn add_to_history(app: AppHandle, word: String) -> Result<(), String> {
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
pub(crate) struct WordMarks {
    pub(crate) learning: Vec<String>,
    pub(crate) learned: Vec<String>,
    pub(crate) ignored: Vec<String>,
}

pub(crate) fn read_word_marks() -> WordMarks {
    fs::read_to_string(data_dir().join("marks.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn get_word_marks() -> WordMarks {
    read_word_marks()
}

// Ставит слову отметку, убирая его из остальных списков; "none" просто убирает отовсюду.
#[tauri::command]
pub(crate) fn set_word_mark(word: String, mark: String) -> Result<WordMarks, String> {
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
pub(crate) fn add_word_marks(words: Vec<String>, mark: String) -> Result<WordMarks, String> {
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
pub(crate) fn read_own_translations() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("own-translations.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn get_own_translations() -> serde_json::Map<String, serde_json::Value> {
    read_own_translations()
}

// Перевод из новых записей заменяет уже существующий перевод того же слова.
#[tauri::command]
pub(crate) fn add_own_translations(entries: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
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
pub(crate) fn set_own_translation(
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
pub(crate) fn read_own_examples() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("own-examples.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn write_own_examples(examples: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let text = serde_json::to_string(examples).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir().join("own-examples.json"), &text)
}

#[tauri::command]
pub(crate) fn get_own_examples() -> serde_json::Map<String, serde_json::Value> {
    read_own_examples()
}

// Задаёт примеры одного слова; пустой список удаляет запись. Возвращает обновлённые примеры.
#[tauri::command]
pub(crate) fn set_own_examples(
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
pub(crate) fn add_own_examples(entries: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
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
pub(crate) async fn export_text_file(app: AppHandle, default_name: String, text: String) -> Result<bool, String> {
    let Some(target) = app.dialog().file().set_file_name(&default_name).blocking_save_file() else {
        return Ok(false);
    };
    let path = target.into_path().map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

// Кэш переводов (data\translation-cache.json): { "en::ru::слово": "перевод" }.
// Порядок записей сохраняется, поэтому при переполнении удаляются самые старые.
pub(crate) const CACHE_LIMIT: usize = 5000;

pub(crate) fn read_translation_cache() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("translation-cache.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn get_cached_translation(key: String) -> Option<String> {
    read_translation_cache()
        .get(&key)
        .and_then(|value| value.as_str().map(String::from))
}

// Сохранённые переводы сразу для многих ключей: список слов читает файл кэша один раз,
// а не по разу на каждое слово. В ответе только те ключи, для которых перевод нашёлся.
#[tauri::command]
pub(crate) fn get_cached_translations(keys: Vec<String>) -> serde_json::Map<String, serde_json::Value> {
    let cache = read_translation_cache();
    keys.into_iter()
        .filter_map(|key| cache.get(&key).filter(|value| value.is_string()).map(|value| (key, value.clone())))
        .collect()
}

#[tauri::command]
pub(crate) fn cache_translation(key: String, translation: String) -> Result<(), String> {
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
pub(crate) const EXAMPLES_CACHE_LIMIT: usize = 3000;

pub(crate) fn read_examples_cache() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("examples-cache.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn get_cached_examples(key: String) -> Option<serde_json::Value> {
    read_examples_cache().get(&key).filter(|value| value.is_array()).cloned()
}

#[tauri::command]
pub(crate) fn cache_examples(key: String, examples: serde_json::Value) -> Result<(), String> {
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
pub(crate) const DEFINITIONS_LIMIT: usize = 3000;
pub(crate) const DEFINITION_MAX_BYTES: usize = 200 * 1024;

pub(crate) fn definitions_dir() -> PathBuf {
    data_dir().join("definitions")
}

// None — слово не годится в имя файла, такая статья просто не сохраняется.
// Приставка "w_" нужна, потому что Windows не разрешает файлы с именами вроде con или nul,
// а это обычные английские слова.
pub(crate) fn definition_path(word: &str) -> Option<PathBuf> {
    let is_safe = !word.is_empty()
        && word.len() <= 60
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, ' ' | '-' | '\''));
    is_safe.then(|| definitions_dir().join(format!("w_{word}.json")))
}

#[tauri::command]
pub(crate) fn get_cached_definition(word: String) -> Option<String> {
    fs::read_to_string(definition_path(&word)?).ok()
}

#[tauri::command]
pub(crate) fn cache_definition(word: String, text: String) -> Result<(), String> {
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
pub(crate) const USER_LIST_MAX_BYTES: u64 = 5 * 1024 * 1024;

pub(crate) fn lists_dir() -> PathBuf {
    data_dir().join("lists")
}

// Путь к файлу .json внутри папки. Имя проверяется, чтобы через него нельзя было
// выйти за пределы папки.
pub(crate) fn json_file_in(dir: PathBuf, file_name: &str) -> Result<PathBuf, String> {
    let is_safe = file_name.ends_with(".json")
        && !file_name.contains("..")
        && !file_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']);
    if !is_safe {
        return Err(format!("invalid file name: {file_name}"));
    }
    Ok(dir.join(file_name))
}

pub(crate) fn user_list_path(file_name: &str) -> Result<PathBuf, String> {
    json_file_in(lists_dir(), file_name)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UserListFile {
    pub(crate) file_name: String,
    pub(crate) text: String,
}

// Возвращает содержимое всех файлов .json из папки списков; разбирает их интерфейс.
#[tauri::command]
pub(crate) fn list_user_lists() -> Vec<UserListFile> {
    json_files_in(lists_dir())
}

// Содержимое всех файлов .json из папки. Слишком большой файл отдаётся пустым:
// интерфейс покажет его как нечитаемый.
pub(crate) fn json_files_in(dir: PathBuf) -> Vec<UserListFile> {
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
pub(crate) fn save_user_list(file_name: String, text: String) -> Result<(), String> {
    let path = user_list_path(&file_name)?;
    if text.len() as u64 > USER_LIST_MAX_BYTES {
        return Err("list file is too large".into());
    }
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&path, &text)
}

#[tauri::command]
pub(crate) fn delete_user_list(file_name: String) -> Result<(), String> {
    let path = user_list_path(&file_name)?;
    let _guard = DATA_LOCK.lock().unwrap();
    fs::remove_file(path).map_err(|e| e.to_string())
}

// Путь к папке с данными программы — показывается на странице настроек.
#[tauri::command]
pub(crate) fn get_data_folder() -> String {
    data_dir().to_string_lossy().into_owned()
}

// Открывает папку с данными программы в Проводнике.
#[tauri::command]
pub(crate) fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn open_lists_folder(app: AppHandle) -> Result<(), String> {
    let dir = lists_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

// Свои наборы предложений: по одному файлу JSON на набор в папке data\packs,
// так же, как свои списки слов. Формат — тот же, что у наборов расширения.
pub(crate) fn packs_dir() -> PathBuf {
    data_dir().join("packs")
}

#[tauri::command]
pub(crate) fn list_sentence_packs() -> Vec<UserListFile> {
    json_files_in(packs_dir())
}

#[tauri::command]
pub(crate) fn save_sentence_pack(file_name: String, text: String) -> Result<(), String> {
    let path = json_file_in(packs_dir(), &file_name)?;
    if text.len() as u64 > USER_LIST_MAX_BYTES {
        return Err("pack file is too large".into());
    }
    let _guard = DATA_LOCK.lock().unwrap();
    write_file_atomic(&path, &text)
}

#[tauri::command]
pub(crate) fn delete_sentence_pack(file_name: String) -> Result<(), String> {
    let path = json_file_in(packs_dir(), &file_name)?;
    let _guard = DATA_LOCK.lock().unwrap();
    fs::remove_file(path).map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn open_packs_folder(app: AppHandle) -> Result<(), String> {
    let dir = packs_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

pub(crate) fn read_sentence_progress() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(data_dir().join("sentence-progress.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

// Номер предложения, показанного в наборе последним, без сдвига; None — набор ещё не начинали.
#[tauri::command]
pub(crate) fn current_sentence_index(pack: String) -> Option<u64> {
    read_sentence_progress().get(&pack).and_then(|value| value.as_u64())
}

// Номер следующего предложения в наборе. Предложения идут подряд, как в расширении,
// а после последнего — снова с первого. Позиция своя у каждого набора и общая для
// страницы «Предложения» и карточки (data\sentence-progress.json: { "набор": номер }).
#[tauri::command]
pub(crate) fn next_sentence_index(pack: String, count: u64) -> Result<u64, String> {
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
