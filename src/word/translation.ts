// Перевод слова на странице слова: свой перевод из списков или сетевой.
import { computed, ref, watch } from "vue";
import type { Settings } from "../settings";
import { currentFailureReason, reportFailure } from "../translate/failureNotice";
import { translateWord } from "../translate/translateText";
import { findOwnTranslation, type OwnTranslations, type UserList } from "../userLists";

export function useWordTranslation(props: {
  word: string;
  settings: Settings;
  userLists: UserList[];
  ownTranslations: OwnTranslations;
}) {
  // Перевод слова: undefined — ещё грузится.
  const translation = ref<string>();
  const translationFailed = ref(false);
  let translateAbort: AbortController | undefined;

  async function loadTranslation() {
    const current = props.word;
    // Перевод прошлого слова больше не нужен — отменяем его запрос.
    translateAbort?.abort();
    const abort = new AbortController();
    translateAbort = abort;
    translation.value = undefined;
    translationFailed.value = false;
    if (!current) return;

    // Свой перевод из списков пользователя важнее сетевого и не требует интернета.
    const own = findOwnTranslation(current, props.userLists, props.ownTranslations);
    if (own) {
      translation.value = own;
      return;
    }

    try {
      const translated = await translateWord(current, props.settings.translationLanguage, abort.signal);
      if (!abort.signal.aborted) translation.value = translated;
    }
    catch {
      if (abort.signal.aborted) return;
      translationFailed.value = true;
      // Не ответил ни один переводчик — об этом сообщает плашка наверху окна.
      reportFailure(currentFailureReason());
    }
  }

  // Карандаш после перевода открывает окно правки слова. Он окрашен акцентным цветом,
  // если перевод свой, а не получен из сети, как в расширении.
  const hasOwnTranslation = computed(() =>
    !!findOwnTranslation(props.word, props.userLists, props.ownTranslations));

  watch(
    [() => props.word, () => props.settings.translationLanguage, () => props.userLists, () => props.ownTranslations],
    loadTranslation,
    { immediate: true },
  );

  return { translation, translationFailed, hasOwnTranslation };
}
