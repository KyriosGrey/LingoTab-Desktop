import { invoke } from "@tauri-apps/api/core";
import type { IWordExample } from "./examples/wordExamples";

// Свои списки слов: по одному файлу JSON на список в папке data\lists.
// Формат файла тот же, что у экспорта расширения, плюс необязательное имя списка:
// { "format": "lingotab-words", "version": 1, "name": "Работа",
//   "words": [{ "word": "deadline", "translation": "крайний срок" }] }
export const WORDS_FILE_FORMAT = "lingotab-words";
export const WORDS_FILE_VERSION = 1;
export const WORD_MAX_LENGTH = 60;
export const TRANSLATION_MAX_LENGTH = 100;
// Свои примеры к слову: те же ограничения, что в расширении.
export const EXAMPLES_MAX_COUNT = 5;
export const EXAMPLE_MAX_LENGTH = 200;

export interface WordEntry {
  word: string;
  translation?: string;
  examples?: IWordExample[];
}

// Внутреннее представление списка. Интерфейс работает только с ним, поэтому другой
// формат файла (например, CSV) добавляется одним новым разборщиком.
export interface UserList {
  fileName: string;
  name: string;
  words: WordEntry[];
  // Файл лежит в папке, но прочитать его как список слов не удалось.
  broken: boolean;
}

// Слова из обычного текстового файла, как в импорте расширения: разделители — пробел,
// табуляция, запятая или перенос строки; слова длиннее 30 символов отбрасываются.
export function parseWordsText(content: string): string[] {
  const words = content
    .split(/[\s,]+/)
    .map((word) => word.trim().toLowerCase())
    .filter((word) => word && word.length <= 30);
  return [...new Set(words)];
}

// Приводит примеры к рабочему виду: предложение обязательно, перевод может быть пустым.
// Принимает объекты { text, translation } и простые строки.
export function cleanExamples(raw: unknown): IWordExample[] {
  if (!Array.isArray(raw)) return [];

  return raw
    .map((item) => {
      const text = typeof item === "string" ? item : item?.text;
      const translation = typeof item?.translation === "string" ? item.translation : "";
      return {
        text: typeof text === "string" ? text.trim().slice(0, EXAMPLE_MAX_LENGTH) : "",
        translation: translation.trim().slice(0, EXAMPLE_MAX_LENGTH),
      };
    })
    .filter(({ text }) => text)
    .slice(0, EXAMPLES_MAX_COUNT);
}

/**
 * Бросает ошибку, если это не JSON или в нём нет списка слов.
 * Разбор намеренно снисходительный, потому что такие файлы часто пишет ИИ-чат:
 * принимаются голый массив вместо обёртки, строки вместо объектов и ответ,
 * оставшийся в обёртке ```json.
 */
export function parseWordsFile(content: string): { name?: string; words: WordEntry[]; skipped: number } {
  const json = content.trim().replace(/^```(?:json)?\s*/i, "").replace(/\s*```$/, "");
  const data = JSON.parse(json);
  const list = Array.isArray(data) ? data : data?.words;
  if (!Array.isArray(list))
    throw new Error("No \"words\" list");

  // По ключу-слову: у повторённого слова остаётся последний перевод.
  const entries = new Map<string, WordEntry>();
  let skipped = 0;

  for (const item of list) {
    const rawWord = typeof item === "string" ? item : item?.word;
    const word = typeof rawWord === "string" ? rawWord.trim().toLowerCase() : "";
    if (!word || word.length > WORD_MAX_LENGTH) {
      skipped++;
      continue;
    }

    const rawTranslation = typeof item?.translation === "string" ? item.translation.trim() : "";
    const translation = rawTranslation.slice(0, TRANSLATION_MAX_LENGTH);
    const examples = cleanExamples(item?.examples);
    const entry: WordEntry = { word };
    if (translation) entry.translation = translation;
    if (examples.length) entry.examples = examples;
    entries.set(word, entry);
  }

  const name = typeof data?.name === "string" ? data.name.trim() : "";
  return { name: name || undefined, words: [...entries.values()], skipped };
}

export function buildWordsFile(name: string, words: WordEntry[]) {
  return { format: WORDS_FILE_FORMAT, version: WORDS_FILE_VERSION, name, words };
}

export async function loadUserLists(): Promise<UserList[]> {
  const files = await invoke<{ fileName: string; text: string }[]>("list_user_lists");

  return files.map(({ fileName, text }) => {
    const fallbackName = fileName.replace(/\.json$/i, "");
    try {
      const { name, words } = parseWordsFile(text);
      return { fileName, name: name || fallbackName, words, broken: false };
    }
    catch {
      return { fileName, name: fallbackName, words: [], broken: true };
    }
  });
}

// Сохраняет список в папку data\lists в аккуратном виде. Файл с тем же именем заменяется.
export function saveUserList(fileName: string, name: string, words: WordEntry[]) {
  const text = JSON.stringify(buildWordsFile(name, words), null, 2);
  return invoke("save_user_list", { fileName, text });
}

export function deleteUserList(fileName: string) {
  return invoke("delete_user_list", { fileName });
}

export function openListsFolder() {
  return invoke("open_lists_folder");
}

// Собственные переводы пользователя, не привязанные к файлам списков (как ключ ut в расширении).
// Сюда попадают переводы из файла, импортированного в «Изучаю».
export type OwnTranslations = Record<string, string>;

export function loadOwnTranslations() {
  return invoke<OwnTranslations>("get_own_translations");
}

export function addOwnTranslations(entries: OwnTranslations) {
  return invoke("add_own_translations", { entries });
}

// Собственные примеры пользователя к словам (как ключ ue в расширении).
// Если у слова есть свои примеры, они показываются вместо примеров Tatoeba.
export type OwnExamples = Record<string, IWordExample[]>;

export function loadOwnExamples() {
  return invoke<OwnExamples>("get_own_examples");
}

// Задаёт примеры одного слова; если после очистки ничего не осталось, запись удаляется.
// Возвращает обновлённые примеры.
export function setOwnExamples(word: string, examples: IWordExample[]) {
  return invoke<OwnExamples>("set_own_examples", {
    word: word.trim().toLowerCase(),
    examples: cleanExamples(examples),
  });
}

export function addOwnExamples(entries: OwnExamples) {
  return invoke("add_own_examples", { entries });
}

// Задаёт собственный перевод одного слова; пустая строка удаляет его.
// Возвращает обновлённые переводы.
export function setOwnTranslation(word: string, translation: string) {
  return invoke<OwnTranslations>("set_own_translation", {
    word: word.trim().toLowerCase(),
    translation: translation.trim().slice(0, TRANSLATION_MAX_LENGTH),
  });
}

// Свой перевод важнее интернета. Сначала смотрим собственные переводы, потом файлы
// своих списков — все, даже не выбранные для показа.
export function findOwnTranslation(word: string, lists: UserList[], own: OwnTranslations): string | undefined {
  const normalized = word.trim().toLowerCase();
  if (own[normalized]) return own[normalized];
  for (const list of lists) {
    const entry = list.words.find((item) => item.word === normalized);
    if (entry?.translation) return entry.translation;
  }
  return undefined;
}

// Запрос для ИИ-чата по словам из «Изучаю» (перенесён из расширения, LearningLearnedWords.vue).
// В первый список попадают слова без своего перевода — им нужны перевод и примеры,
// во второй — слова с переводом, но без примеров: им нужны только примеры, чтобы
// не затереть перевод пользователя. На английском по той же причине, что и запрос ниже.
export function buildLearningAiPrompt(untranslated: string[], withoutExamples: string[], targetLanguageName: string) {
  const EXAMPLES_COUNT = 3;
  const exampleEntry = { text: "<sentence with the word>", translation: `<its translation into ${targetLanguageName}>` };
  const examples = Array.from({ length: EXAMPLES_COUNT }, () => exampleEntry);
  const lines = [
    `For each word below, write ${EXAMPLES_COUNT} short, natural example sentences showing its most common meanings, each with a translation into ${targetLanguageName}. The words may be in different languages; detect each word's language yourself and write the sentences in that language.`,
    `Words in the first list also need a translation into ${targetLanguageName}: 1-3 common meanings, comma-separated, max 100 characters. For words in the second list leave out "translation" - the user already has one.`,
    "Keep every sentence and its translation under 200 characters.",
    "Reply with JSON only, in exactly this format:",
    "",
    JSON.stringify({
      format: WORDS_FILE_FORMAT,
      version: WORDS_FILE_VERSION,
      words: [
        { word: "apple", translation: "<translation>", examples },
        { word: "bargain", examples },
      ],
    }, null, 2),
  ];
  if (untranslated.length || !withoutExamples.length)
    lines.push("", "Words that need a translation and examples:", untranslated.join("\n") || "<paste your words here>");
  if (withoutExamples.length)
    lines.push("", "Words that need examples only:", withoutExamples.join("\n"));
  return lines.join("\n");
}

// Запрос на английском намеренно: чат-модели надёжнее всего следуют спецификации формата на английском.
export function buildAiPrompt(targetLanguageName: string) {
  return [
    "Help me build a vocabulary list for LingoTab, an app for learning English words.",
    "",
    "First ask me these questions, one at a time, and wait for each answer:",
    "1. What topic or situation should the words cover? (Or I can paste my own list of words.)",
    "2. What is my English level (A1-C2)?",
    "3. How many words do I want? (Suggest 30.)",
    "",
    "Then write the list. Rules:",
    "- English words or short phrases (up to 4 words), lowercase, no duplicates.",
    `- Translate each one into ${targetLanguageName}: 1-3 most common meanings, comma-separated, max 100 characters.`,
    "- Give the list a short name in the \"name\" field.",
    "- Reply with a single JSON code block and nothing else, in exactly this format:",
    "",
    JSON.stringify(buildWordsFile("<short list name>", [
      { word: "deadline", translation: `<translation into ${targetLanguageName}>` },
      { word: "to postpone", translation: `<translation into ${targetLanguageName}>` },
    ]), null, 2),
  ].join("\n");
}
