<script lang="ts">
// Что спрятано под спойлером на странице слова: само слово, его перевод или ничего.
export type SpoilerMode = "none" | "word" | "translation";
</script>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import Skeleton from "./components/Skeleton.vue";
import TranslationTooltip from "./components/TranslationTooltip.vue";
import type { IWordDefinition } from "./dictionary/wordEntry";
import { loadWordEntry } from "./dictionary/wordProvider";
import { getWordExamples, type IWordExample } from "./examples/wordExamples";
import { highlightWord } from "./highlightWord";
import { t } from "./i18n";
import { markOf, type WordMark, type WordMarks } from "./marks";
import type { Settings } from "./settings";
import ActionButton from "./components/ActionButton.vue";
import PrimaryButton from "./components/PrimaryButton.vue";
import RepetitionStrip from "./components/RepetitionStrip.vue";
import { currentFailureReason, reportFailure } from "./translate/failureNotice";
import { guessSourceLanguage, translateWord } from "./translate/translateText";
import { findOwnTranslation, type OwnExamples, type OwnTranslations, type UserList } from "./userLists";

const props = defineProps<{
  word: string
  // Режим спойлера для этого показа слова; id меняется при каждом новом показе.
  spoiler: { mode: SpoilerMode, id: number }
  settings: Settings
  userLists: UserList[]
  ownTranslations: OwnTranslations
  ownExamples: OwnExamples
  marks: WordMarks
}>();

const emit = defineEmits<{
  // Показать следующее случайное слово.
  next: []
  mark: [word: string, mark: WordMark | "none"]
  // Открыть окно правки слова (перевод и примеры).
  edit: [word: string]
}>();

const currentMark = computed(() => markOf(props.word.toLowerCase(), props.marks));

// Спойлер, как на карточке и в расширении: спрятано слово (с транскрипцией) или перевод
// (с карандашом), пока не нажали «Показать». Настройку выключили — ничего не прячется.
const spoilerRevealed = ref(false);
watch(() => props.spoiler.id, () => (spoilerRevealed.value = false));
const hidden = computed<SpoilerMode>(() =>
  props.settings.hideUnderSpoiler && !spoilerRevealed.value ? props.spoiler.mode : "none");

// В окне отметка работает как переключатель: повторное нажатие её снимает.
function toggleMark(mark: WordMark) {
  emit("mark", props.word.toLowerCase(), currentMark.value === mark ? "none" : mark);
}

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

// Словарная статья: значения по частям речи, транскрипция, произношение.
const definition = ref<IWordDefinition>();
const isLoading = ref(false);
const loadFailed = ref(false);
const activeMeaningIndex = ref(0);
let latestRequestedWord = "";

// У слова с несколькими происхождениями (wine, bear, lead) словарь отдаёт части речи
// по каждому происхождению отдельно: Noun, Verb, Noun, Verb. Склеиваем одинаковые в одну
// вкладку: порядок — по первому появлению, значения — по порядку, без повторов.
function mergeSamePartsOfSpeech(entry: IWordDefinition): IWordDefinition {
  const meanings: IWordDefinition["meanings"] = [];
  for (const meaning of entry.meanings) {
    const same = meanings.find((m) => m.partOfSpeech === meaning.partOfSpeech);
    if (!same) {
      meanings.push({ ...meaning, definitions: [...meaning.definitions] });
      continue;
    }
    for (const def of meaning.definitions)
      if (!same.definitions.some((d) => d.definition === def.definition))
        same.definitions.push(def);
  }
  return { ...entry, meanings };
}

async function loadDefinition() {
  const current = props.word;
  latestRequestedWord = current;
  definition.value = undefined;
  loadFailed.value = false;
  activeMeaningIndex.value = 0;
  if (!current) return;

  isLoading.value = true;
  try {
    const entries = await loadWordEntry(current, props.settings.dictionarySource);
    // Пока шла загрузка, могли выбрать другое слово — тогда этот ответ уже не нужен.
    if (latestRequestedWord !== current) return;
    definition.value = entries[0] && mergeSamePartsOfSpeech(entries[0]);
    loadFailed.value = !entries[0];
  }
  catch {
    if (latestRequestedWord === current) loadFailed.value = true;
  }
  finally {
    if (latestRequestedWord === current) isLoading.value = false;
  }
}

watch(
  [() => props.word, () => props.settings.translationLanguage, () => props.userLists, () => props.ownTranslations],
  loadTranslation,
  { immediate: true },
);
watch(
  [() => props.word, () => props.settings.dictionarySource],
  loadDefinition,
  { immediate: true },
);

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
// Заглушка на вкладке примеров держится не дольше этого времени. Сам запрос продолжается
// в фоне: если ответ придёт позже, вкладка «Примеры» появится, а примеры сохранятся на диск.
const EXAMPLES_SKELETON_MS = 8000;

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

function selectMeaning(index: number) {
  activeMeaningIndex.value = index;
  isExamplesTabActive.value = false;
}

// Открывает слово в переводчике Google в браузере.
function openGoogleTranslate() {
  const params = new URLSearchParams({
    sl: guessSourceLanguage(props.word),
    tl: props.settings.translationLanguage,
    text: props.word,
    op: "translate",
  });
  openUrl(`https://translate.google.com/?${params}`);
}

// «Скрыть слово» на экране «значения не нашлись»: слово скрывается, и сразу открывается другое.
function ignoreAndNext() {
  emit("mark", props.word.toLowerCase(), "ignored");
  emit("next");
}

function openTatoeba() {
  openUrl("https://tatoeba.org");
}

// Тот же выбор, что в расширении (Phonetic.vue): лучше всего запись и со звуком, и с транскрипцией.
const phonetic = computed(() => {
  const phonetics = definition.value?.phonetics ?? [];
  return phonetics.find((p) => p.audio && p.text)
    || phonetics.find((p) => p.audio)
    || phonetics.find((p) => p.text);
});

const activeMeaning = computed(() => definition.value?.meanings[activeMeaningIndex.value]);

function listen() {
  if (phonetic.value?.audio)
    new Audio(phonetic.value.audio).play();
}

// Длинное слово не помещается в строку с кнопками: шрифт уменьшается ровно настолько,
// чтобы слово влезло, но не мельче WORD_MIN_FONT. Если и этого мало — многоточие,
// полное слово видно в подсказке. Ширина текста растёт пропорционально размеру шрифта,
// поэтому нужный размер считается одним делением.
const WORD_FONT = 56;
const WORD_MIN_FONT = 32;
const headwordEl = ref<HTMLElement>();
const wordEl = ref<HTMLElement>();
const isWordCut = ref(false);

function fitWord() {
  const el = wordEl.value;
  if (!el) return;
  el.style.fontSize = "";
  isWordCut.value = false;
  if (el.scrollWidth <= el.clientWidth) return;
  // Запас 2 %: ширины округляются до пикселя, и размер «впритык» иногда всё же даёт многоточие.
  const size = Math.max(WORD_MIN_FONT, Math.floor(WORD_FONT * 0.98 * el.clientWidth / el.scrollWidth));
  el.style.fontSize = `${size}px`;
  isWordCut.value = el.scrollWidth > el.clientWidth;
}

// Пересчёт — при новом слове, после раскрытия спойлера, при изменении ширины окна
// и когда догрузится шрифт Inter: до этого слово меряется запасным шрифтом другой ширины.
const headwordObserver = new ResizeObserver(() => fitWord());
onMounted(() => {
  if (headwordEl.value) headwordObserver.observe(headwordEl.value);
  document.fonts.addEventListener("loadingdone", fitWord);
  document.fonts.ready.then(fitWord);
});
onBeforeUnmount(() => {
  headwordObserver.disconnect();
  document.fonts.removeEventListener("loadingdone", fitWord);
});
watch([() => props.word, hidden, () => phonetic.value?.audio], async () => {
  await nextTick();
  fitWord();
});
</script>

<template>
  <div class="word-view">
    <template v-if="word">
      <!-- Повторение выученного слова: над основным словом, если в «Выучил» есть слова. -->
      <RepetitionStrip
        v-if="settings.repetitionStrip"
        :marks="marks"
        :exclude="word"
        :language="settings.translationLanguage"
        :user-lists="userLists"
        :own-translations="ownTranslations"
        @mark="(target, mark) => emit('mark', target, mark)"
      />

      <!-- Шапка (макет «Screen · Слово»): слово и кнопка произношения слева, действия справа. -->
      <div ref="headwordEl" class="word-view__headword">
        <div v-if="hidden === 'word'" class="word-view__spoiler">
          <Skeleton width="295px" height="60px" />
          <PrimaryButton class="word-view__spoiler-btn" @click="spoilerRevealed = true">
            <svg class="word-view__eye" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5M12 17c-2.76 0-5-2.24-5-5s2.24-5 5-5s5 2.24 5 5s-2.24 5-5 5m0-8c-1.66 0-3 1.34-3 3s1.34 3 3 3s3-1.34 3-3s-1.34-3-3-3" />
            </svg>
            {{ t("card.showWord") }}
          </PrimaryButton>
        </div>
        <template v-else>
          <h2 ref="wordEl" class="word-view__word text-display-56" :title="isWordCut ? word : undefined">{{ word }}</h2>
          <!-- Транскрипции в макете нет на экране: она показывается в подсказке кнопки звука. -->
          <button
            v-if="phonetic?.audio"
            class="word-view__action"
            :data-tip="phonetic.text ? `${t('action.listen')} ${phonetic.text}` : t('action.listen')"
            :aria-label="t('action.listen')"
            @click="listen"
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M3 10v4c0 .55.45 1 1 1h3l3.29 3.29c.63.63 1.71.18 1.71-.71V6.41c0-.89-1.08-1.34-1.71-.71L7 9H4c-.55 0-1 .45-1 1m13.5 2A4.5 4.5 0 0 0 14 7.97v8.05c1.48-.73 2.5-2.25 2.5-4.02M14 4.45v.2c0 .38.25.71.6.85C17.18 6.53 19 9.06 19 12s-1.82 5.47-4.4 6.5c-.36.14-.6.47-.6.85v.2c0 .63.63 1.07 1.21.85C18.6 19.11 21 15.84 21 12s-2.4-7.11-5.79-8.4c-.58-.23-1.21.22-1.21.85" />
            </svg>
          </button>
        </template>

        <div class="word-view__spacer" />

        <button class="word-view__action" data-tip="Google Translate" aria-label="Google Translate" @click="openGoogleTranslate">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12.87 15.07l-2.54-2.51l.03-.03A17.5 17.5 0 0 0 14.07 6H17V4h-7V2H8v2H1v1.99h11.17C11.5 7.92 10.44 9.75 9 11.35C8.07 10.32 7.3 9.19 6.69 8h-2c.73 1.63 1.73 3.17 2.98 4.56l-5.09 5.02L4 19l5-5l3.11 3.11zM18.5 10h-2L12 22h2l1.12-3h4.75L21 22h2zm-2.62 7l1.62-4.33L19.12 17z" /></svg>
        </button>
        <!-- Как на карточке: слово в «Изучаю» — следующий шаг «Выучил» (галочка). Выученное слово
             показывает подсвеченную галочку, нажатие возвращает его в «Изучаю». -->
        <button
          v-if="currentMark === 'learning' || currentMark === 'learned'"
          class="word-view__action"
          :class="{ 'word-view__action--active': currentMark === 'learned' }"
          :data-tip="currentMark === 'learned' ? t('action.backToLearning') : t('action.markLearned')"
          :aria-label="currentMark === 'learned' ? t('action.backToLearning') : t('action.markLearned')"
          @click="emit('mark', word.toLowerCase(), currentMark === 'learned' ? 'learning' : 'learned')"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10s10-4.48 10-10S17.52 2 12 2m0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8s8 3.59 8 8s-3.59 8-8 8m4.59-12.42L10 14.17l-2.59-2.58L6 13l4 4l8-8z" /></svg>
        </button>
        <button
          v-else
          class="word-view__action"
          :data-tip="t('action.markLearning')"
          :aria-label="t('action.markLearning')"
          @click="emit('mark', word.toLowerCase(), 'learning')"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M17 11v6.97l-5-2.14l-5 2.14V5h6V3H7c-1.1 0-2 .9-2 2v16l7-3l7 3V11zm4-4h-2v2h-2V7h-2V5h2V3h2v2h2z" /></svg>
        </button>
        <button
          class="word-view__action"
          :class="{ 'word-view__action--active': currentMark === 'ignored' }"
          :data-tip="currentMark === 'ignored' ? t('action.unhide') : t('action.ignore')"
          :aria-label="currentMark === 'ignored' ? t('action.unhide') : t('action.ignore')"
          @click="toggleMark('ignored')"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 7c2.76 0 5 2.24 5 5c0 .65-.13 1.26-.36 1.83l2.92 2.92c1.51-1.26 2.7-2.89 3.43-4.75c-1.73-4.39-6-7.5-11-7.5c-1.4 0-2.74.25-3.98.7l2.16 2.16C10.74 7.13 11.35 7 12 7M2 4.27l2.28 2.28l.46.46A11.8 11.8 0 0 0 1 12c1.73 4.39 6 7.5 11 7.5c1.55 0 3.03-.3 4.38-.84l.42.42L19.73 22L21 20.73L3.27 3zM7.53 9.8l1.55 1.55c-.05.21-.08.43-.08.65c0 1.66 1.34 3 3 3c.22 0 .44-.03.65-.08l1.55 1.55c-.67.33-1.41.53-2.2.53c-2.76 0-5-2.24-5-5c0-.79.2-1.53.53-2.2m4.31-.78l3.15 3.15l.02-.16c0-1.66-1.34-3-3-3z" /></svg>
        </button>
        <button class="word-view__next text-body-13" @click="emit('next')">
          {{ t("action.next") }}
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path fill="currentColor" d="M5 13h11.17l-4.88 4.88c-.39.39-.39 1.03 0 1.42s1.02.39 1.41 0l6.59-6.59a.996.996 0 0 0 0-1.41l-6.58-6.6a.996.996 0 1 0-1.41 1.41L16.17 11H5c-.55 0-1 .45-1 1s.45 1 1 1" />
          </svg>
        </button>
      </div>

      <!-- Плашка перевода с полоской слева; карандаш открывает окно правки слова. -->
      <div class="word-view__callout" :class="{ 'word-view__spoiler': hidden === 'translation' }">
        <template v-if="hidden === 'translation'">
          <Skeleton width="230px" height="24px" />
          <PrimaryButton class="word-view__spoiler-btn" @click="spoilerRevealed = true">
            <svg class="word-view__eye" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5M12 17c-2.76 0-5-2.24-5-5s2.24-5 5-5s5 2.24 5 5s-2.24 5-5 5m0-8c-1.66 0-3 1.34-3 3s1.34 3 3 3s3-1.34 3-3s-1.34-3-3-3" />
            </svg>
            {{ t("card.showTranslation") }}
          </PrimaryButton>
        </template>
        <template v-else>
          <p v-if="translation" class="word-view__translation text-heading-18">{{ translation }}</p>
          <p v-else-if="translationFailed" class="word-view__note text-body-13">{{ t("common.translationUnavailable") }}</p>
          <Skeleton v-else width="230px" height="24px" />

          <button
            v-if="translation || translationFailed"
            class="word-view__edit-btn"
            :class="{ 'word-view__edit-btn--own': hasOwnTranslation }"
            :data-tip="hasOwnTranslation ? t('action.editOwnTranslation') : t('action.editTranslation')"
            :aria-label="t('action.editTranslation')"
            @click="emit('edit', word)"
          >
            <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M14.06 9.02l.92.92L5.92 19H5v-.92zM17.66 3c-.25 0-.51.1-.7.29l-1.83 1.83l3.75 3.75l1.83-1.83a.996.996 0 0 0 0-1.41l-2.34-2.34c-.2-.2-.45-.29-.71-.29m-3.6 3.19L3 17.25V21h3.75L17.81 9.94z" /></svg>
          </button>
        </template>
      </div>

      <div v-if="isLoading && !hasExamples" class="word-view__meanings">
        <div class="word-view__list">
          <div v-for="n of 3" :key="n" class="word-view__item">
            <Skeleton width="70%" height="24px" />
            <Skeleton width="45%" height="16px" />
          </div>
        </div>
      </div>

      <div v-else-if="definition || hasExamples" class="word-view__meanings">
        <!-- Вкладки-«таблетки»: примеры и части речи. -->
        <div class="word-view__pills">
          <button
            v-if="hasExamples"
            class="word-view__pill text-body-13"
            :class="{ 'word-view__pill--active': showExamples }"
            @click="isExamplesTabActive = true"
          >
            {{ t("word.examples") }}
          </button>
          <button
            v-for="(meaning, index) of definition?.meanings"
            :key="index"
            class="word-view__pill text-body-13"
            :class="{ 'word-view__pill--active': !showExamples && index === activeMeaningIndex }"
            @click="selectMeaning(index)"
          >
            {{ meaning.partOfSpeech }}
          </button>
        </div>

        <div v-if="showExamples" class="word-view__list">
          <!-- Под спойлером примеры выдали бы и слово, и перевод, поэтому они тоже закрыты. -->
          <template v-if="isExamplesLoading || hidden !== 'none'">
            <div v-for="n of (isExamplesLoading ? 3 : examples.length)" :key="n" class="word-view__item">
              <Skeleton width="70%" height="24px" />
              <Skeleton width="45%" height="16px" />
            </div>
          </template>
          <template v-else>
            <div v-for="example of examples" :key="example.text" class="word-view__item word-view__item--example">
              <p class="word-view__sentence text-heading-18">
                <span
                  v-for="(part, index) of highlightWord(example.text, word)"
                  :key="index"
                  :class="{ 'word-view__hit': part.hit }"
                >{{ part.text }}</span>
              </p>
              <p v-if="example.translation" class="word-view__sentence-translation text-body-13">{{ example.translation }}</p>
            </div>
          </template>

          <p class="word-view__examples-source text-caption-12">
            <template v-if="hasOwnExamples">{{ t("word.ownExamples") }}</template>
            <template v-else>
              {{ t("word.examplesSource") }}
              <button class="word-view__source-link" @click="openTatoeba">Tatoeba</button>
            </template>
          </p>
        </div>

        <div v-else-if="activeMeaning" class="word-view__list">
          <div v-for="(def, index) of activeMeaning.definitions" :key="index" class="word-view__item">
            <p class="word-view__def text-body-16">
              {{ def.definition }}
              <TranslationTooltip :text="def.definition" :translation-language="settings.translationLanguage" />
            </p>
            <p v-if="def.example" class="word-view__example text-body-13-italic">
              <span
                v-for="(part, partIndex) of highlightWord(def.example, word)"
                :key="partIndex"
                :class="{ 'word-view__hit': part.hit }"
              >{{ part.text }}</span>
              <TranslationTooltip :text="def.example" :translation-language="settings.translationLanguage" />
            </p>
          </div>
        </div>
      </div>

      <!-- Как в расширении: если значений нет, вместо них предлагаются действия. -->
      <div v-else-if="loadFailed" class="word-view__not-found">
        <p class="word-view__note text-body-13">{{ t("word.notFound") }}</p>
        <div class="word-view__not-found-actions">
          <ActionButton @click="ignoreAndNext">{{ t("action.ignore") }}</ActionButton>
          <ActionButton @click="openGoogleTranslate">Google Translate</ActionButton>
          <PrimaryButton @click="emit('next')">{{ t("word.anotherWord") }}</PrimaryButton>
        </div>
      </div>
    </template>

    <div v-else class="word-view__empty">
      <p class="word-view__empty-title text-heading-18">{{ t("word.emptyTitle") }}</p>
      <p class="word-view__note text-body-13">
        {{ t("word.emptyText") }}
      </p>
      <button class="word-view__next text-body-13" @click="emit('next')">
        {{ t("word.random") }}
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M5 13h11.17l-4.88 4.88c-.39.39-.39 1.03 0 1.42s1.02.39 1.41 0l6.59-6.59a.996.996 0 0 0 0-1.41l-6.58-6.6a.996.996 0 1 0-1.41 1.41L16.17 11H5c-.55 0-1 .45-1 1s.45 1 1 1" />
        </svg>
      </button>
    </div>
  </div>
</template>

<style scoped>
/* Расстояния по макету: шапка → плашка перевода 18, плашка → вкладки 32, вкладки → список 18. */
.word-view {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.word-view__headword {
  display: flex;
  align-items: center;
  gap: 14px;
  min-height: 60px;
}

.word-view__spacer {
  flex: 1;
}

/* Кнопка «Дальше» из расширения (Actions.vue). */
.word-view__next {
  display: inline-flex;
  align-items: center;
  align-self: flex-start;
  gap: 2px;
  padding: 8px 8px 8px 12px;
  border-radius: 4px;
  border: 1px solid var(--accent-color-hover);
  background: var(--accent-color-tint);
  color: var(--next-btn-text);
  white-space: nowrap;
  transition: background-color 0.15s ease-in-out, color 0.15s ease-in-out;
}
.word-view__next:hover {
  background: var(--accent-color);
  border-color: var(--accent-color);
  color: var(--on-accent-color);
}
.word-view__next svg {
  width: 18px;
  height: 18px;
}
.word-view__headword .word-view__next {
  align-self: center;
}

.word-view__not-found {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 14px;
}

.word-view__not-found-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.word-view__empty {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 48px 0;
}

/* Кнопка-значок (компонент "Word/Action Button"). */
.word-view__action {
  display: inline-flex;
  flex-shrink: 0;
  padding: 6px;
  border: none;
  border-radius: 4px;
  background: var(--overlay-weak);
  color: var(--color);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.word-view__action:hover {
  background: var(--overlay-strong);
}
.word-view__action--active {
  color: var(--accent-color-hover);
}
.word-view__action svg {
  width: 24px;
  height: 24px;
}

/* Для многоточия у длинного слова нужен overflow: hidden, но он обрезал бы хвосты букв
   (g, y, p внизу, выносные элементы сверху и справа): строка 60 px у шрифта 56 px им тесна.
   Поэтому рамка слова расширена внутренним запасом, а отрицательный отступ возвращает
   его обратно — место слова в строке не меняется. */
.word-view__word {
  min-width: 0;
  margin: -10px -6px -12px 0;
  padding: 10px 6px 12px 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-transform: capitalize;
  user-select: text;
}

/* Плашка перевода: мягкая фирменная заливка и полоска 3 px слева. */
.word-view__callout {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 48px;
  padding: 12px 12px 12px 16px;
  border-radius: 6px;
  border-left: 3px solid var(--accent-color);
  background: var(--accent-color-tint);
}

/* Спойлер: заглушка на месте слова или перевода и кнопка «Показать» поверх неё, как на карточке.
   Высота заглушки та же, что у открытого текста, поэтому страница не прыгает при раскрытии. */
.word-view__spoiler {
  position: relative;
  display: flex;
  align-items: center;
}
.word-view__spoiler-btn {
  position: absolute;
  left: 0;
  top: 50%;
  transform: translateY(-50%);
}
.word-view__callout .word-view__spoiler-btn {
  left: 16px;
}
.word-view__eye {
  width: 16px;
  height: 16px;
}

/* Карандаш после перевода, как в расширении (Word.vue): серый — перевод из сети,
   акцентный — собственный перевод пользователя. */
.word-view__edit-btn {
  display: inline-flex;
  flex-shrink: 0;
  padding: 4px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--text-secondary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.word-view__callout .word-view__edit-btn {
  margin-left: auto;
}
.word-view__edit-btn svg {
  width: 16px;
  height: 16px;
}
.word-view__edit-btn:hover {
  background-color: var(--overlay-weak);
  color: var(--color);
}
.word-view__edit-btn--own,
.word-view__edit-btn--own:hover {
  color: var(--accent-color-hover);
}

.word-view__translation,
.word-view__note,
.word-view__empty-title {
  margin: 0;
}

.word-view__translation {
  user-select: text;
}

.word-view__note {
  color: var(--text-secondary);
}

.word-view__meanings {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding-top: 14px;
}

/* Вкладки-«таблетки». Рамка есть и у невыбранных (прозрачная), чтобы ряд не прыгал. */
.word-view__pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.word-view__pill {
  padding: 6px 14px;
  border: 1px solid transparent;
  border-radius: 100px;
  background: none;
  color: var(--text-secondary);
  text-transform: capitalize;
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.word-view__pill:hover:not(.word-view__pill--active) {
  background: var(--overlay-weak);
  color: var(--color);
}
.word-view__pill--active {
  border-color: var(--accent-color-hover);
  background: var(--accent-color-tint);
  color: var(--color);
}

.word-view__list {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

/* Пример или значение — с полоской 2 px слева, как у плашки перевода. */
.word-view__item {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-left: 16px;
  border-left: 2px solid var(--accent-color-hover);
}
.word-view__item--example {
  gap: 3px;
}

.word-view__sentence,
.word-view__sentence-translation,
.word-view__def,
.word-view__example {
  margin: 0;
  user-select: text;
}
.word-view__sentence {
  color: var(--text-secondary);
}
.word-view__sentence-translation {
  color: var(--text-tertiary);
}
.word-view__def {
  color: var(--text-secondary);
}
.word-view__def::first-letter {
  text-transform: uppercase;
}
.word-view__example {
  color: var(--text-tertiary);
}
.word-view__example::before {
  content: "— ";
}

/* Изучаемое слово в примере: основной цвет и подчёркивание. */
.word-view__hit {
  color: var(--color);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.word-view__examples-source {
  display: flex;
  align-items: center;
  gap: 4px;
  margin: 0;
  color: var(--text-tertiary);
}

.word-view__source-link {
  padding: 0;
  border: none;
  background: none;
  font: inherit;
  color: inherit;
  text-decoration: underline;
}
.word-view__source-link:hover {
  color: var(--color);
}
</style>
