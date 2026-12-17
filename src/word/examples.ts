// Примеры использования на странице слова: свои примеры пользователя или примеры Tatoeba.
import { computed, ref, watch } from "vue";
import { getWordExamples, type IWordExample } from "../examples/wordExamples";
import type { Settings } from "../settings";
import type { OwnExamples } from "../userLists";

// Заглушка на вкладке примеров держится не дольше этого времени. Сам запрос продолжается
// в фоне: если ответ придёт позже, вкладка «Примеры» появится, а примеры сохранятся на диск.
const EXAMPLES_SKELETON_MS = 8000;

export function useWordExamples(props: { word: string; settings: Settings; ownExamples: OwnExamples }) {
  // Примеры использования. Как в расширении, их вкладка стоит первой и открыта по умолчанию:
  // примеры показывают слово в деле. Свои примеры пользователя заменяют примеры Tatoeba,
  // и запрос к Tatoeba тогда не делается вовсе.
  const ownExamples = computed(() => props.ownExamples[props.word.toLowerCase()] ?? []);
  const hasOwnExamples = computed(() => ownExamples.value.length > 0);
  const tatoebaExamples = ref<IWordExample[]>([]);
  const examples = computed(() => hasOwnExamples.value ? ownExamples.value : tatoebaExamples.value);
  const isExamplesLoading = ref(false);
  const isExamplesTabActive = ref(true);
  let latestExamplesWord = "";

  async function loadExamples() {
    const current = props.word;
    latestExamplesWord = current;
    tatoebaExamples.value = [];
    isExamplesLoading.value = false;
    isExamplesTabActive.value = true;
    if (!current || !props.settings.showWordExamples || hasOwnExamples.value) return;

    isExamplesLoading.value = true;
    let gaveUpWaiting = false;
    const skeletonTimer = window.setTimeout(() => {
      if (latestExamplesWord !== current) return;
      gaveUpWaiting = true;
      isExamplesLoading.value = false;
    }, EXAMPLES_SKELETON_MS);

    const found = await getWordExamples(current, props.settings.translationLanguage);
    window.clearTimeout(skeletonTimer);
    // Пока шла загрузка, могли выбрать другое слово — тогда этот ответ уже не нужен.
    if (latestExamplesWord !== current) return;
    // Опоздавшие примеры не должны выдёргивать человека из значений, которые он уже читает:
    // вкладка появляется, но сама не открывается.
    if (gaveUpWaiting && found.length) isExamplesTabActive.value = false;
    tatoebaExamples.value = found;
    isExamplesLoading.value = false;
  }

  watch(
    [() => props.word, () => props.settings.translationLanguage, () => props.settings.showWordExamples, hasOwnExamples],
    loadExamples,
    { immediate: true },
  );

  const hasExamples = computed(() => examples.value.length > 0 || isExamplesLoading.value);
  const showExamples = computed(() => hasExamples.value && isExamplesTabActive.value);

  return { hasOwnExamples, examples, isExamplesLoading, isExamplesTabActive, hasExamples, showExamples };
}
