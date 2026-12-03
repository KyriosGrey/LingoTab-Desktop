import WORD_LISTS from "./data/words";
import { invoke } from "@tauri-apps/api/core";
import type { WordMarks } from "./marks";
import type { Settings } from "./settings";
import type { UserList } from "./userLists";

export { WORD_LISTS };

// Случайное слово для показа, по возможности не совпадающее с `exclude`.
// undefined — показывать нечего: все слова из выбранных списков скрыты.
//
// Правила те же, что в расширении (useWord.ts):
// - включён режим «Только изучаемые слова» и список «Изучаю» не пуст — слова берутся из него,
//   скрытые при этом не учитываются;
// - иначе слова берутся из выбранных списков (встроенных и своих) за вычетом скрытых.
export function pickRandomWord(
  settings: Settings,
  userLists: UserList[],
  marks: WordMarks,
  exclude?: string,
): string | undefined {
  let pool: string[];

  if (settings.learningOnly && marks.learning.length) {
    pool = marks.learning;
  }
  else {
    const builtIn = WORD_LISTS as Record<string, { list: string[] }>;
    const words = new Set<string>();

    for (const listKey of settings.selectedWordLists)
      builtIn[listKey]?.list.forEach((word) => words.add(word));
    for (const list of userLists) {
      if (settings.selectedUserLists.includes(list.fileName))
        list.words.forEach(({ word }) => words.add(word));
    }
    // Если выбранные списки пусты (например, файл удалили из папки вручную), берём все встроенные.
    if (!words.size)
      Object.values(builtIn).forEach(({ list }) => list.forEach((word) => words.add(word)));

    const ignored = new Set(marks.ignored);
    pool = [...words].filter((word) => !ignored.has(word));
  }

  const candidates = pool.length > 1 ? pool.filter((word) => word !== exclude) : pool;
  return candidates[Math.floor(Math.random() * candidates.length)];
}

// История показанных слов: новые сверху, без повторов. Файл ведёт ядро программы,
// поэтому быстрые нажатия «Дальше» записываются по очереди и не затирают друг друга.
export function getHistory() {
  return invoke<string[]>("get_history");
}

export function addToHistory(word: string) {
  // История не критична: если запись не удалась, карточка продолжает работать.
  return invoke("add_to_history", { word }).catch(() => {});
}
