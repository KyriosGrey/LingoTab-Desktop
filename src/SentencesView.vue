<script setup lang="ts">
// Страница «Предложения»: тренировка грамматики на готовых предложениях и выбор набора.
// Перенесено из расширения (SmartSentencePractice.vue и настройки Smart Sentences).
// Грамматический справочник пока не перенесён.
import { computed, nextTick, onMounted, ref, watch } from "vue";
import EmptyState from "./components/EmptyState.vue";
import GrammarReference from "./components/GrammarReference.vue";
import Icon from "./components/Icon.vue";
import IconButton from "./components/IconButton.vue";
import InfoTip from "./components/InfoTip.vue";
import PrimaryButton from "./components/PrimaryButton.vue";
import SentenceQuiz from "./components/SentenceQuiz.vue";
import Toggle from "./components/Toggle.vue";
import { t, tc } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "./settings";
import { createPackPrompt } from "./sentences/createPackPrompt";
import {
  BUILT_IN,
  builtInLanguage,
  currentSentenceIndex,
  hasOptions,
  loadActivePack,
  loadOwnPacks,
  nextSentenceIndex,
  PACK_MAX_BYTES,
  parsePack,
  type ActivePack,
  type HintData,
  type PackFile,
} from "./sentences/packs";

const props = defineProps<{
  settings: Settings
  // Открытая вкладка: тренировка или наборы. Хранится в главном окне, потому что
  // тот же выбор продублирован подпунктами бокового меню.
  tab: "practice" | "packs"
}>();

const emit = defineEmits<{
  update: [key: keyof Settings, value: Settings[keyof Settings]]
  "update:tab": [tab: "practice" | "packs"]
  saveFailed: []
  // Счётчики для подпунктов бокового меню: «Тренировка 57/100», «Наборы 3».
  counts: [progress: string | undefined, packs: number]
}>();

const activeTab = computed({
  get: () => props.tab,
  set: (tab: "practice" | "packs") => emit("update:tab", tab),
});

// ---------- набор и текущее предложение ----------
const ownPacks = ref<PackFile[]>([]);
const active = ref<ActivePack>();
const index = ref(0);
const loading = ref(true);

const sentence = computed(() => active.value?.pack.sentences[index.value]);
const quizHint = computed(() =>
  props.settings.sentenceHints && sentence.value && hasOptions(sentence.value)
    ? sentence.value.hint as HintData
    : undefined);
// Простая текстовая подсказка (у своих наборов бывает вместо вариантов ответа).
const textHint = computed(() =>
  props.settings.sentenceHints && typeof sentence.value?.hint === "string" ? sentence.value.hint : "");

// Ответ показан: в упражнении — после верного варианта или двух ошибок, в поле ввода — после «Проверить».
const answered = ref(false);
const input = ref("");
// Панель «Справка» по грамматике справа.
const referenceOpen = ref(false);
const inputEl = ref<HTMLTextAreaElement>();

async function reloadPacks() {
  ownPacks.value = await loadOwnPacks();
}

// Открывает предложение, на котором остановились (оно же могло только что быть на карточке);
// если набор ещё не начинали — первое.
async function loadPack() {
  loading.value = true;
  try {
    await reloadPacks();
    active.value = await loadActivePack(props.settings, ownPacks.value);
    if (active.value)
      index.value = (await currentSentenceIndex(active.value)) ?? await nextSentenceIndex(active.value);
  }
  catch {
    active.value = undefined;
  }
  finally {
    loading.value = false;
    resetAnswer();
  }
}

function resetAnswer() {
  answered.value = false;
  input.value = "";
  nextTick(() => inputEl.value?.focus());
}

async function next() {
  if (!active.value) return;
  index.value = await nextSentenceIndex(active.value);
  resetAnswer();
}

// Поле ввода работает как в расширении: первое нажатие Enter показывает ответ, второе —
// следующее предложение. Shift+Enter переносит строку.
function onEnter(event: KeyboardEvent) {
  if (event.shiftKey) return;
  event.preventDefault();
  onCheckOrNext();
}

function onCheckOrNext() {
  if (!answered.value) answered.value = true;
  else next();
}

watch(() => [props.settings.sentencePack, props.settings.translationLanguage], loadPack);
onMounted(loadPack);

// ---------- наборы ----------
const fileInput = ref<HTMLInputElement>();
const message = ref<{ text: string, isError: boolean }>();
const pendingDelete = ref<string>();

const builtInFallback = computed(() => builtInLanguage(props.settings.translationLanguage) !== props.settings.translationLanguage);

// Строка состояния внизу тренировки: набор · номер предложения / всего · тема.
const packName = computed(() =>
  props.settings.sentencePack === BUILT_IN ? t("packs.builtin") : props.settings.sentencePack.replace(/\.json$/i, ""));
const progress = computed(() => active.value ? `${index.value + 1}/${active.value.pack.sentences.length}` : undefined);
const statusLine = computed(() => [
  packName.value,
  active.value ? `${index.value + 1} / ${active.value.pack.sentences.length}` : "",
  sentence.value?.tense ?? "",
].filter(Boolean).join(" · "));
const progressPercent = computed(() =>
  active.value ? Math.round((index.value + 1) / active.value.pack.sentences.length * 100) : 0);

// Встроенный набор плюс все файлы в папке наборов, включая нечитаемые: они тоже видны в списке.
watch([progress, () => ownPacks.value.length], () => emit("counts", progress.value, 1 + ownPacks.value.length), { immediate: true });

function toggleHints() {
  emit("update", "sentenceHints", !props.settings.sentenceHints);
}

function select(pack: string) {
  if (props.settings.sentencePack !== pack) emit("update", "sentencePack", pack);
}

async function onFileChosen(event: Event) {
  const inputElement = event.target as HTMLInputElement;
  const file = inputElement.files?.[0];
  inputElement.value = "";
  if (!file) return;

  if (file.size > PACK_MAX_BYTES) {
    message.value = { text: t("import.tooBig"), isError: true };
    return;
  }

  let pack;
  try {
    pack = parsePack(await file.text());
  }
  catch {
    message.value = { text: t("packs.readError"), isError: true };
    return;
  }

  const fileName = `${file.name.replace(/\.[^.]+$/, "")}.json`;
  try {
    await invoke("save_sentence_pack", { fileName, text: JSON.stringify(pack, null, 2) });
  }
  catch {
    message.value = undefined;
    emit("saveFailed");
    return;
  }

  // Как в расширении: принятый набор сразу становится активным.
  await reloadPacks();
  emit("update", "sentencePack", fileName);
  message.value = { text: t("packs.imported", { count: pack.sentences.length }), isError: false };
}

async function onDelete(fileName: string) {
  if (pendingDelete.value !== fileName) {
    pendingDelete.value = fileName;
    return;
  }
  pendingDelete.value = undefined;
  try {
    await invoke("delete_sentence_pack", { fileName });
  }
  catch {
    emit("saveFailed");
    return;
  }
  // Удалили активный набор — возвращаемся к встроенному.
  if (props.settings.sentencePack === fileName) emit("update", "sentencePack", BUILT_IN);
  await reloadPacks();
}

async function copyPrompt() {
  // Шаг 4 запроса описывает путь в программе подписями её интерфейса на текущем языке.
  const stepFour = `In LingoTab, open "${t("nav.sentences")}" in the side menu, go to "${t("sub.packs")}", press "${t("packs.import")}" and pick the file you just saved.`;
  await navigator.clipboard.writeText(createPackPrompt(stepFour));
  message.value = { text: t("userLists.copied"), isError: false };
}
</script>

<template>
  <div class="sentences">
    <!-- «Тренировка» и «Наборы» переключаются подпунктами бокового меню.
         Страницы переключаются через v-show, а не v-if: иначе при возврате на «Тренировку»
         упражнение начиналось бы заново, а кнопка «Дальше» оставалась бы видна. -->

    <!-- ========== Тренировка ========== -->
    <div v-show="activeTab === 'practice'" class="sentences__page">
      <EmptyState
        v-if="!loading && !sentence"
        icon="sentences"
        :title="t('sentences.noPackTitle')"
        :text="t('sentences.noPackText')"
      >
        <PrimaryButton @click="activeTab = 'packs'">{{ t("sentences.openPacks") }}</PrimaryButton>
      </EmptyState>

      <template v-else-if="sentence">
        <!-- Главное на экране — задание; заголовка страницы нет, название видно в меню. -->
        <div class="practice">
          <div class="practice__task">
            <p class="practice__eyebrow text-body-13">
              {{ answered && !quizHint ? t("sentences.originalLabel") : t("sentences.translatePrompt") }}
            </p>
            <p class="practice__sentence text-heading-32">
              {{ answered && !quizHint ? sentence.text : sentence.translation }}
            </p>
          </div>

          <p v-if="textHint" class="practice__text-hint text-body-16">{{ textHint }}</p>

          <!-- Упражнение с вариантами ответа -->
          <SentenceQuiz v-if="quizHint" :key="`${active?.key}:${index}`" :hint="quizHint" @resolved="answered = true" />

          <!-- Поле ввода, как в расширении -->
          <textarea
            v-else
            ref="inputEl"
            v-model="input"
            class="practice__input text-body-16"
            :placeholder="t('sentences.inputPlaceholder')"
            :aria-label="t('sentences.inputPlaceholder')"
            @keydown.enter="onEnter"
          />

          <!-- Слева — режим подсказок: тихая надпись, при наведении появляется переключатель.
               Щелчок по надписи тоже переключает. Справа — «Дальше» / «Проверить». -->
          <div class="practice__footer">
            <div
              class="practice__hints"
              role="switch"
              tabindex="0"
              :aria-checked="settings.sentenceHints"
              :title="t('packs.hintsDescription')"
              @click="toggleHints"
              @keydown.enter.prevent="toggleHints"
              @keydown.space.prevent="toggleHints"
            >
              <span class="practice__hints-label text-body-13">
                {{ settings.sentenceHints ? t("sentences.hintsOn") : t("sentences.hintsOff") }}
              </span>
              <Toggle class="practice__hints-toggle" :model-value="settings.sentenceHints" tabindex="-1" />
            </div>

            <!-- Справа — «Открыть справку» и «Дальше» / «Проверить». -->
            <div class="practice__actions">
              <button class="practice__reference text-body-13" @click="referenceOpen = !referenceOpen">
                <Icon name="word" />
                {{ t("reference.open") }}
              </button>
              <PrimaryButton v-if="quizHint && answered" @click="next">{{ t("action.next") }} →</PrimaryButton>
              <PrimaryButton v-else-if="!quizHint" @click="onCheckOrNext">
                {{ answered ? `${t("action.next")} →` : t("sentences.check") }}
              </PrimaryButton>
            </div>
          </div>
        </div>

        <!-- Строка состояния прижата к низу окна: прогресс набора — второстепенное. -->
        <div class="practice__status">
          <div class="practice__progress">
            <div class="practice__progress-fill" :style="{ width: `${progressPercent}%` }" />
          </div>
          <p class="practice__status-text text-caption-12">{{ statusLine }}</p>
        </div>

        <Transition name="reference">
          <GrammarReference
            v-if="referenceOpen && activeTab === 'practice'"
            :tense="sentence.tense"
            :language="settings.translationLanguage"
            @close="referenceOpen = false"
          />
        </Transition>
      </template>
    </div>

    <!-- ========== Наборы ========== -->
    <div v-show="activeTab === 'packs'" class="sentences__page sentences__page--packs">
      <!-- Шапка как у «Мой список слов»: название, число наборов, пояснение и значки действий. -->
      <div class="packs__header">
        <div class="packs__title">
          <div class="packs__title-line">
            <h2 class="packs__name text-heading-32">{{ t("sub.packs") }}</h2>
            <span class="packs__count text-body-16">{{ tc("packs.count", 1 + ownPacks.length) }}</span>
          </div>
          <p class="packs__hint text-body-13">{{ t("packs.description") }}</p>
        </div>
        <div class="packs__actions">
          <IconButton icon="import" :label="t('packs.import')" @click="fileInput?.click()" />
          <IconButton icon="folder" :label="t('action.openFolder')" @click="invoke('open_packs_folder')" />
          <span class="packs__divider" />
          <IconButton icon="ai" :label="t('packs.createWithAi')" @click="copyPrompt" />
          <input ref="fileInput" class="packs__file-input" type="file" accept=".json,application/json" @change="onFileChosen">
        </div>
      </div>

      <p v-if="message" class="packs__message text-body-13" :class="{ 'packs__message--error': message.isError }">
        {{ message.text }}
      </p>

      <div class="packs__list">
        <label class="packs__row" :class="{ 'packs__row--selected': settings.sentencePack === 'builtin' }">
          <input type="radio" class="packs__radio" :checked="settings.sentencePack === 'builtin'" @change="select('builtin')">
          <span class="packs__main">
            <span class="text-body-16">{{ t("packs.builtin") }}</span>
            <span class="packs__meta text-caption-12">
              {{ t("packs.builtinDescription") }}
              <template v-if="builtInFallback"> {{ t("packs.builtinFallback") }}</template>
            </span>
          </span>
        </label>

        <label
          v-for="file of ownPacks"
          :key="file.fileName"
          class="packs__row"
          :class="{
            'packs__row--selected': settings.sentencePack === file.fileName,
            'packs__row--confirm': pendingDelete === file.fileName,
            'packs__row--broken': file.broken,
          }"
        >
          <input
            type="radio"
            class="packs__radio"
            :disabled="file.broken"
            :checked="settings.sentencePack === file.fileName"
            @change="select(file.fileName)"
          >
          <span class="packs__main">
            <template v-if="!file.broken">
              <span class="text-body-16">{{ file.fileName.replace(/\.json$/i, "") }}</span>
              <span class="packs__meta text-caption-12">{{ file.fileName }}</span>
            </template>
            <span v-else class="packs__broken text-body-13">{{ t("userLists.unreadable", { file: file.fileName }) }}</span>
          </span>
          <button
            class="packs__delete text-body-13"
            :class="{ 'packs__delete--confirm': pendingDelete === file.fileName }"
            @click.prevent="onDelete(file.fileName)"
            @blur="pendingDelete = undefined"
          >
            {{ pendingDelete === file.fileName ? t("userLists.deleteConfirm") : t("userLists.delete") }}
          </button>
        </label>
      </div>

      <InfoTip>{{ t("packs.ownDescription") }}</InfoTip>
    </div>
  </div>
</template>

<style scoped>
/* Страница занимает всю высоту окна: строка состояния тренировки стоит у нижнего края. */
.sentences {
  display: flex;
  flex-direction: column;
  flex: 1;
}

.sentences__page {
  display: flex;
  flex-direction: column;
  flex: 1;
}
.sentences__page--packs {
  gap: 20px;
}

/* ---------- Тренировка ---------- */
.practice {
  display: flex;
  flex-direction: column;
  gap: 36px;
  padding-top: 14px;
}

.practice__task {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.practice__eyebrow,
.practice__sentence,
.practice__text-hint,
.practice__status-text {
  margin: 0;
}

.practice__eyebrow {
  color: var(--text-tertiary);
}

.practice__sentence {
  color: var(--color);
  user-select: text;
}

.practice__text-hint {
  color: var(--text-secondary);
}

/* Поле ввода (компонент "Sentence Input"). */
.practice__input {
  width: 100%;
  min-height: 96px;
  padding: 12px 14px;
  resize: vertical;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--overlay-weak);
  color: var(--color);
  font-family: inherit;
  user-select: text;
  outline: none;
  transition: border-color 0.15s ease-in-out;
}
.practice__input::placeholder {
  color: var(--text-tertiary);
}
.practice__input:focus {
  border-color: var(--accent-color-hover);
}

.practice__footer {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 34px;
}

/* Надпись о подсказках (компонент "Hints Control"). Подложка при наведении выступает на 10 px
   влево, поэтому в обычном состоянии текст стоит ровно по краю задания. Переключатель занимает
   место всегда, а виден только при наведении — так ничего не сдвигается. */
.practice__hints {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  height: 32px;
  margin-left: -10px;
  padding: 0 10px;
  border-radius: 6px;
  outline: none;
  cursor: pointer;
  transition: background-color 0.13s ease-in-out;
}
.practice__hints-label {
  color: var(--text-tertiary);
  transition: color 0.13s ease-in-out;
}
.practice__hints-toggle {
  pointer-events: none;
  opacity: 0;
  transition: opacity 0.13s ease-in-out;
}
.practice__hints:hover,
.practice__hints:focus-visible {
  background: var(--overlay-weak);
}
.practice__hints:hover .practice__hints-label,
.practice__hints:focus-visible .practice__hints-label {
  color: var(--color);
}
.practice__hints:hover .practice__hints-toggle,
.practice__hints:focus-visible .practice__hints-toggle {
  opacity: 1;
}

.practice__actions {
  display: flex;
  align-items: center;
  gap: 20px;
  margin-left: auto;
}

/* «Открыть справку» (компонент "Reference Link"): второстепенное действие рядом с главным. */
.practice__reference {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border: none;
  border-radius: 6px;
  background: var(--overlay-weak);
  color: var(--text-secondary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.practice__reference:hover {
  background: var(--overlay-strong);
  color: var(--color);
}
.practice__reference svg {
  width: 20px;
  height: 20px;
}

/* Панель справки выезжает справа. */
.reference-enter-active,
.reference-leave-active {
  transition: transform 0.2s ease-out, opacity 0.2s ease-out;
}
.reference-enter-from,
.reference-leave-to {
  transform: translateX(24px);
  opacity: 0;
}

/* Строка состояния (компонент "Practice Status Bar"): у нижнего края окна, ниже обычного
   нижнего отступа страницы. */
.practice__status {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: auto;
  margin-bottom: -30px;
  padding-top: 36px;
}

.practice__progress {
  height: 4px;
  border-radius: 2px;
  background: var(--overlay-strong);
  overflow: hidden;
}
.practice__progress-fill {
  height: 100%;
  border-radius: 2px;
  /* Серая (макет 29.11.2026): фиолетовой на экране остаётся только главная кнопка. */
  background: var(--text-tertiary);
}

.practice__status-text {
  color: var(--text-tertiary);
}

/* ---------- Наборы ---------- */
.packs__header {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.packs__title {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
  min-width: 0;
}

.packs__title-line {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

.packs__name,
.packs__hint,
.packs__message {
  margin: 0;
}

.packs__count {
  color: var(--text-tertiary);
}

.packs__hint {
  max-width: 500px;
  color: var(--text-secondary);
}

.packs__actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.packs__divider {
  width: 1px;
  height: 20px;
  background: var(--overlay-strong);
}

.packs__file-input {
  display: none;
}

.packs__message {
  color: var(--success-color);
}
.packs__message--error {
  color: var(--error-color);
}

/* Строка набора (компонент "Pack Row"): выбранный подсвечен, у своих наборов при наведении
   появляется «Удалить». */
.packs__list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.packs__row {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 12px 14px;
  border-radius: 8px;
  cursor: pointer;
  transition: background-color 0.13s ease-in-out;
}
.packs__row:hover {
  background: var(--overlay-weak);
}
.packs__row--selected,
.packs__row--selected:hover {
  background: var(--accent-color-tint);
}

.packs__radio {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--accent-color);
}
.packs__radio:disabled {
  opacity: 0.4;
}

.packs__main {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.packs__meta {
  color: var(--text-tertiary);
}

.packs__broken {
  color: var(--error-color);
}

.packs__delete {
  flex-shrink: 0;
  padding: 0;
  border: none;
  background: none;
  color: var(--text-secondary);
  opacity: 0;
  transition: color 0.13s ease-in-out, opacity 0.13s ease-in-out;
}
.packs__row:hover .packs__delete,
.packs__row--broken .packs__delete,
.packs__delete:focus-visible,
.packs__delete--confirm {
  opacity: 1;
}
.packs__delete:hover,
.packs__delete--confirm {
  color: var(--error-color);
}
</style>
