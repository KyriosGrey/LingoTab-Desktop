// Перенесено из расширения (src/composables/useTranslateText.ts): та же цепочка
// «кэш → Google → MyMemory». Кэш лежит в файле data\translation-cache.json,
// читает и пополняет его ядро программы.
import { invoke } from "@tauri-apps/api/core";
import { fetchWithTimeout } from "./fetchWithTimeout";
import { fetchTranslationFallback } from "./myMemoryTranslation";
import { fetchWordTranslationFallback } from "./wiktionaryWordTranslation";

// Формат ключа тот же, что в расширении (gtr_cache_v1).
function key(text: string, sl: string, tl: string) {
  return `${sl}::${tl}::${text.trim().toLowerCase()}`;
}

// Неофициальный JSON-эндпоинт Google Translate.
// Возвращает структуру типа [[["перевод","original",...],...],...]
async function fetchTranslate(text: string, sl: string, tl: string, signal?: AbortSignal): Promise<string> {
  const q = encodeURIComponent(text);
  const url = `https://translate.googleapis.com/translate_a/single?client=gtx&sl=${sl}&tl=${tl}&dt=t&q=${q}`;
  const res = await fetchWithTimeout(url, undefined, { signal });
  if (!res.ok)
    throw new Error(`Translate HTTP ${res.status}`);
  const data = await res.json() as any;
  const chunks: string[] = (data?.[0] || [])
    .map((seg: any) => seg?.[0])
    .filter(Boolean);
  return chunks.join("").trim();
}

// Латиница считается английским; для остального язык определяет сервис. Не "auto" для всего:
// автоопределение ошибается на коротких английских словах ("die" → африкаанс).
export function guessSourceLanguage(text: string): "en" | "auto" {
  return /^[a-z' -]+$/i.test(text) ? "en" : "auto";
}

// Сохранённые переводы для списка слов одним обращением к ядру, без сети.
// В ответе только слова, для которых перевод нашёлся.
export async function getCachedTranslations(texts: string[], tl: string): Promise<Record<string, string>> {
  const target = tl.toLowerCase();
  const textByKey = new Map(texts.map((text) => [key(text, guessSourceLanguage(text), target), text]));
  const found = await invoke<Record<string, string>>("get_cached_translations", { keys: [...textByKey.keys()] });
  return Object.fromEntries(Object.entries(found).map(([k, translation]) => [textByKey.get(k)!, translation]));
}

// Перевод самого слова (заголовок на карточке и на странице слова): та же цепочка, что у
// translate(), плюс последнее звено — таблицы переводов Wiktionary. Оно годится только для
// отдельных английских слов, поэтому значения и примеры через него не переводятся.
//
// Перевод из Wiktionary намеренно не попадает в кэш, как и в расширении: там переводы
// сгруппированы по смыслам в порядке страницы, а не по частоте, и первым может оказаться
// редкое значение. Без кэша при следующем открытии слова обычные переводчики получат новую попытку.
export async function translateWord(text: string, tl: string, signal?: AbortSignal): Promise<string> {
  const sl = guessSourceLanguage(text);
  try {
    return await translate(text, tl, signal, sl);
  }
  catch (error) {
    if (signal?.aborted || sl !== "en")
      throw error;
    const fallback = await fetchWordTranslationFallback(text, tl.toLowerCase());
    if (!fallback)
      throw error;
    // Wiktionary помечает ударение в русских и украинских словах отдельным знаком ("жа́тва").
    // В переводе он не нужен.
    return fallback.replace(/\u0301/g, "");
  }
}

// Только сохранённый перевод, без обращения к сети.
export function getCachedTranslation(text: string, tl: string, sl = "en") {
  return invoke<string | null>("get_cached_translation", { key: key(text, sl, tl.toLowerCase()) });
}

// Бросает ошибку, если не сработал ни один источник или запрос отменён через `signal`.
export async function translate(text: string, tl: string, signal?: AbortSignal, sl = "en"): Promise<string> {
  const target = tl.toLowerCase();
  const k = key(text, sl, target);
  const cached = await invoke<string | null>("get_cached_translation", { key: k });
  if (cached)
    return cached;

  let translated: string;
  try {
    translated = await fetchTranslate(text, sl, target, signal);
    if (!translated)
      throw new Error("Empty translation");
  }
  catch {
    // Отменённый запрос не должен превращаться в обращение к запасному сервису.
    if (signal?.aborted)
      throw new Error("Translate aborted");
    const fallback = await fetchTranslationFallback(text, sl, target, signal);
    if (!fallback)
      throw new Error("Translate unavailable");
    translated = fallback;
  }

  // Сбой записи кэша не должен лишать пользователя уже полученного перевода.
  invoke("cache_translation", { key: k, translation: translated }).catch(() => {});
  return translated;
}
