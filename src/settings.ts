import { invoke } from "@tauri-apps/api/core";
import type { ThemeSetting } from "./theme";

// Должно совпадать со структурой Settings в src-tauri/src/lib.rs.
export interface Settings {
  cardIntervalMinutes: number;
  cardVisibleSeconds: number;
  // Сколько висит карточка-предложение.
  sentenceVisibleSeconds: number;
  // Анимация появления карточки.
  cardAnimation: "slide-up" | "slide-side" | "fade" | "pop" | "none";
  hideAfterLeaveMs: number;
  restartTimerAfterReveal: boolean;
  cardClickAction: "double" | "single" | "none";
  translationLanguage: string;
  dictionarySource: "auto" | "wiktionary" | "dictionaryapi";
  selectedWordLists: string[];
  selectedUserLists: string[];
  learningOnly: boolean;
  repetitionFrequency: number;
  showWordExamples: boolean;
  sidebarCollapsed: boolean;
  // Код языка интерфейса или "auto" — язык системы.
  uiLanguage: string;
  // Тема оформления: тёмная, светлая или как в системе.
  theme: ThemeSetting;
  // Карточка прячет слово или перевод за кнопкой «Показать».
  hideUnderSpoiler: boolean;
  // Место карточки на экране, выбранное пользователем; null — правый нижний угол.
  cardPosition: { x: number, y: number } | null;
  // Масштаб карточки-уведомления и масштаб главного окна, в процентах.
  cardScale: number;
  windowScale: number;
  // Каждая N-я карточка — предложение; 0 — выключено.
  sentenceEvery: number;
  // На странице «Предложения» выбирать вариант ответа вместо ввода.
  sentenceHints: boolean;
  // Набор предложений: "builtin" или имя файла из папки data\packs.
  sentencePack: string;
  // Сколько раз карточка показала подсказку про смахивание.
  swipeHintsShown: number;
  // Полоска «Повторение» над словом в главном окне; на карточки не влияет.
  repetitionStrip: boolean;
  // Окно первого запуска пройдено (false только у новой установки).
  onboardingDone: boolean;
  // Голосовые диалоги: ключ Gemini API, голос, лимит реплик, изменённые блоки промта
  // (нет блока — текст по умолчанию из dialogs/prompt.ts) и тема прошлого разговора.
  geminiKey: string;
  dialogVoice: string;
  dialogMaxTurns: number;
  dialogPrompt: Record<string, string>;
  dialogLastTopic: string;
}

export function getSettings() {
  return invoke<Settings>("get_settings");
}

export function setSettings(settings: Settings) {
  return invoke("set_settings", { settings });
}
