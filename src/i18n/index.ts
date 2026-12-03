// Перевод интерфейса самой программы. Устроен так же, как в расширении (src/i18n):
// en.ts — эталон со всеми ключами, остальные языки могут переводить не всё,
// недостающая фраза берётся из английского по каждому ключу отдельно.
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { en, type MessageKey } from "./en";
import { ru } from "./ru";
import { uk } from "./uk";
import { pl } from "./pl";
import { de } from "./de";
import { fr } from "./fr";
import { es } from "./es";
import { pt } from "./pt";
import { ja } from "./ja";
import { zhCN } from "./zh-CN";
import { ko } from "./ko";
import { hi } from "./hi";

export type { MessageKey };

// Реестр переводов. Чтобы добавить язык:
// 1. скопировать en.ts в <код>.ts, перевести значения, тип — Partial<Record<MessageKey, string>>;
// 2. добавить строку сюда и название языка в LANGUAGE_NAMES;
// 3. добавить подписи меню трея для этого языка в ядре (TRAY_LABELS в src-tauri/src/lib.rs).
// Выпадающий список «Язык интерфейса» и выбор языка в режиме «Авто» подхватят его сами.
const translations: Record<string, Partial<Record<MessageKey, string>>> = {
  en,
  ru,
  uk,
  pl,
  de,
  fr,
  es,
  pt,
  ja,
  "zh-CN": zhCN,
  ko,
  hi,
};

// Названия языков для списка «Язык интерфейса» — на самом языке, их не переводят.
const LANGUAGE_NAMES: Record<string, string> = {
  en: "English",
  ru: "Русский",
  uk: "Українська",
  pl: "Polski",
  de: "Deutsch",
  fr: "Français",
  es: "Español",
  pt: "Português",
  ja: "日本語",
  "zh-CN": "简体中文",
  ko: "한국어",
  hi: "हिन्दी",
};

export const UI_LANGUAGES = Object.keys(translations).map((code) => ({
  code,
  name: LANGUAGE_NAMES[code] ?? code,
}));

// Текущий язык интерфейса. Это ref, поэтому смена языка сразу перерисовывает окно:
// t() читает его при каждой отрисовке.
export const uiLanguage = ref("en");

// Какой язык показывать, решает ядро: оно знает и настройку, и язык системы, и ему же
// нужен этот ответ для меню трея. Вызывается до первой отрисовки окна (main.ts),
// чтобы интерфейс не мигал английским, и после смены настройки языка.
export async function refreshUiLanguage() {
  const code = await invoke<string>("get_ui_language");
  uiLanguage.value = translations[code] ? code : "en";
}

// Текст с числом в нужной форме: tc("marks.words", 22) → «22 слова». Формы лежат под ключами
// <ключ>.one / .few / .many / .other — какая нужна, решают правила языка (Intl.PluralRules).
export function tc(base: string, count: number): string {
  const form = new Intl.PluralRules(uiLanguage.value).select(count);
  const key = (`${base}.${form}` in en ? `${base}.${form}` : `${base}.other`) as MessageKey;
  return t(key, { count });
}

// Единственный способ получить текст интерфейса. Подстановки: t("nav.version", { version: "0.1.0" }).
export function t(key: MessageKey, params?: Record<string, string | number>): string {
  let text: string = translations[uiLanguage.value]?.[key] ?? en[key];
  if (params) {
    for (const [name, value] of Object.entries(params))
      text = text.replace(`{${name}}`, String(value));
  }
  return text;
}
