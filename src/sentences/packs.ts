// Наборы предложений: встроенный и свои файлы в папке data\packs. Какой набор активен,
// хранится в настройке sentencePack ("builtin" или имя файла). Позиция в наборе общая для
// карточки и страницы «Предложения» и хранится в ядре.
import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "../settings";
import { getBuiltInPackForLanguage, hasBuiltInPackFor } from "./builtInPacks";
import { validateAndNormalizePack, type Pack, type Sentence } from "./packValidator";

export type { HintData, HintOption, Sentence } from "./packValidator";

export const BUILT_IN = "builtin";
// Те же ограничения, что у импорта списков слов.
export const PACK_MAX_BYTES = 5 * 1024 * 1024;

export interface PackFile {
  fileName: string
  pack?: Pack
  // Файл лежит в папке, но прочитать его как набор не удалось.
  broken: boolean
}

// Активный набор и ключ, под которым ядро хранит позицию в нём.
export interface ActivePack {
  key: string
  pack: Pack
}

// Бросает ошибку, если это не набор предложений. Как и у списков слов, принимается ответ
// ИИ-чата, оставшийся в обёртке ```json.
export function parsePack(text: string): Pack {
  const json = text.trim().replace(/^```(?:json)?\s*/i, "").replace(/\s*```$/, "");
  const pack = validateAndNormalizePack(JSON.parse(json));
  if (!pack.sentences.length) throw new Error("Empty pack");
  return pack;
}

export async function loadOwnPacks(): Promise<PackFile[]> {
  const files = await invoke<{ fileName: string, text: string }[]>("list_sentence_packs");
  return files.map(({ fileName, text }) => {
    try {
      return { fileName, pack: parsePack(text), broken: false };
    }
    catch {
      return { fileName, broken: true };
    }
  });
}

// Какой вариант встроенного набора используется для языка перевода: свой или русский.
export function builtInLanguage(translationLanguage: string) {
  return hasBuiltInPackFor(translationLanguage) ? translationLanguage : "ru";
}

// Набор, выбранный в настройках. undefined — набора нет (свой файл удалили или он испорчен).
export async function loadActivePack(settings: Settings, ownPacks?: PackFile[]): Promise<ActivePack | undefined> {
  if (settings.sentencePack === BUILT_IN) {
    const language = builtInLanguage(settings.translationLanguage);
    // Через тот же нормализатор, что и свои наборы: он перемешивает варианты ответа,
    // иначе во встроенном наборе верный вариант всегда стоял бы первым.
    const pack = validateAndNormalizePack(await getBuiltInPackForLanguage(language));
    return { key: `${BUILT_IN}:${language}`, pack };
  }
  const files = ownPacks ?? await loadOwnPacks();
  const file = files.find(({ fileName }) => fileName === settings.sentencePack);
  return file?.pack ? { key: file.fileName, pack: file.pack } : undefined;
}

// Следующее предложение набора: предложения идут подряд, после последнего — снова первое.
export async function nextSentenceIndex(active: ActivePack) {
  return invoke<number>("next_sentence_index", { pack: active.key, count: active.pack.sentences.length });
}

// Предложение, на котором остановились (показанное последним), или undefined, если набор ещё не начинали.
export async function currentSentenceIndex(active: ActivePack) {
  const index = await invoke<number | null>("current_sentence_index", { pack: active.key });
  return index !== null && index < active.pack.sentences.length ? index : undefined;
}

// Следующее предложение для карточки. undefined — показывать нечего, будет обычное слово.
export async function nextSentenceForCard(settings: Settings): Promise<Sentence | undefined> {
  try {
    const active = await loadActivePack(settings);
    if (!active) return undefined;
    return active.pack.sentences[await nextSentenceIndex(active)];
  }
  catch {
    return undefined;
  }
}

// У предложения есть упражнение с вариантами ответа (а не просто текстовая подсказка).
export function hasOptions(sentence: Sentence) {
  return typeof sentence.hint === "object" && !!sentence.hint?.options?.length;
}
