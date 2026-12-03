import { invoke } from "@tauri-apps/api/core";

// Отметки слов, как в расширении: «Изучаю» (Learning), «Выучил» (Learned) и «Скрытые» (ignored).
// Слово находится не больше чем в одном списке. Хранит их ядро в файле data\marks.json.
export interface WordMarks {
  learning: string[];
  learned: string[];
  ignored: string[];
}

export type WordMark = keyof WordMarks;

export function getWordMarks() {
  return invoke<WordMarks>("get_word_marks");
}

// Ставит слову отметку, убирая его из остальных списков; "none" просто убирает отовсюду.
// Возвращает обновлённые списки.
export function setWordMark(word: string, mark: WordMark | "none") {
  return invoke<WordMarks>("set_word_mark", { word, mark });
}

// Добавляет в список сразу много слов (импорт из файла). Возвращает обновлённые списки.
export function addWordMarks(words: string[], mark: WordMark) {
  return invoke<WordMarks>("add_word_marks", { words, mark });
}

export function markOf(word: string, marks: WordMarks): WordMark | undefined {
  return (["learning", "learned", "ignored"] as const).find((mark) => marks[mark].includes(word));
}
