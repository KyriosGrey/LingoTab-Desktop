<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import ActionButton from "./components/ActionButton.vue";
import EmptyState from "./components/EmptyState.vue";
import Icon from "./components/Icon.vue";
import IconButton from "./components/IconButton.vue";
import InfoTip from "./components/InfoTip.vue";
import Modal from "./components/Modal.vue";
import PrimaryButton from "./components/PrimaryButton.vue";
import SearchInput from "./components/SearchInput.vue";
import Select from "./components/Select.vue";
import LANGUAGES from "./data/googleTranslateLanguages";
import { t, tc, type MessageKey } from "./i18n";
import { addWordMarks, type WordMark, type WordMarks } from "./marks";
import { getCachedTranslations } from "./translate/translateText";
import {
  addOwnExamples,
  addOwnTranslations,
  buildLearningAiPrompt,
  buildWordsFile,
  findOwnTranslation,
  parseWordsFile,
  parseWordsText,
  type OwnExamples,
  type OwnTranslations,
  type UserList,
  type WordEntry,
} from "./userLists";

const props = defineProps<{
  marks: WordMarks
  userLists: UserList[]
  ownTranslations: OwnTranslations
  ownExamples: OwnExamples
  translationLanguage: string
  // Включён ли режим «Только изучаемые слова»: если нет, под списком «Изучаю» показывается подсказка о нём.
  learningOnly: boolean
  // Какой из трёх списков открыт: его выбирают подпунктами бокового меню.
  tab: WordMark
}>();

const emit = defineEmits<{
  // Поставить слову другую отметку ("none" — убрать из списков).
  mark: [word: string, mark: WordMark | "none"]
  // Открыть слово на вкладке «Слово».
  select: [word: string]
  // Открыть окно правки слова; пустая строка — добавить новое слово.
  edit: [word: string]
  // Списки изменились на диске (импорт) — их нужно перечитать.
  changed: []
  // Запись в папку программы не удалась.
  saveFailed: []
  // Перейти на страницу «Источники слов».
  openSources: []
}>();

const TABS: { key: WordMark, titleKey: MessageKey, hintKey: MessageKey, importTitleKey: MessageKey, fileName: string }[] = [
  { key: "learning", titleKey: "tab.learning", hintKey: "marks.hintLearning", importTitleKey: "import.titleLearning", fileName: "lingotab-learning.txt" },
  { key: "learned", titleKey: "tab.learned", hintKey: "marks.hintLearned", importTitleKey: "import.titleLearned", fileName: "lingotab-learned.txt" },
  { key: "ignored", titleKey: "tab.ignored", hintKey: "marks.hintIgnored", importTitleKey: "import.titleIgnored", fileName: "lingotab-hidden.txt" },
];

// Те же ограничения, что у импорта своих списков.
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const MAX_WORDS = 20000;

const activeTab = computed(() => props.tab);
const activeTabInfo = computed(() => TABS.find((tab) => tab.key === activeTab.value)!);

// Переводы под словами: свой перевод пользователя, а если его нет — сохранённый перевод
// из сети. Сеть ради списка не запрашивается, как и в расширении.
const cachedTranslations = ref<Record<string, string>>({});

watch(
  [() => props.marks[activeTab.value], () => props.translationLanguage],
  async ([list, language]) => {
    cachedTranslations.value = await getCachedTranslations(list, language);
  },
  { immediate: true },
);

function ownTranslationOf(word: string) {
  return findOwnTranslation(word, props.userLists, props.ownTranslations);
}

// Сортировка и поиск по списку. Те же режимы, что у кнопки сортировки в расширении;
// «сначала с моим переводом» есть только у списка «Изучаю».
type SortMode = "newest" | "oldest" | "aToZ" | "zToA" | "ownFirst";
const sortMode = ref<SortMode>("newest");
const searchQuery = ref("");

const sortOptions = computed(() => {
  const options: { value: SortMode, text: string }[] = [
    { value: "newest", text: t("sort.newest") },
    { value: "oldest", text: t("sort.oldest") },
    { value: "aToZ", text: t("sort.aToZ") },
    { value: "zToA", text: t("sort.zToA") },
  ];
  if (activeTab.value === "learning")
    options.push({ value: "ownFirst", text: t("sort.ownFirst") });
  return options;
});

const allWords = computed(() => props.marks[activeTab.value]);

const words = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();
  // В файле новые слова стоят в конце.
  const list = allWords.value.filter((word) => word.includes(query));

  switch (sortMode.value) {
    case "oldest": return list;
    case "aToZ": return list.sort((a, b) => a.localeCompare(b));
    case "zToA": return list.sort((a, b) => b.localeCompare(a));
    case "ownFirst": return list.sort((a, b) =>
      Number(!!ownTranslationOf(b)) - Number(!!ownTranslationOf(a)) || a.localeCompare(b));
    default: return list.reverse();
  }
});

// Разобранный файл, который ждёт подтверждения в окне предпросмотра.
const pendingImport = ref<{
  target: WordMark
  titleKey: MessageKey
  words: string[]
  translations: OwnTranslations
  examples: OwnExamples
  skipped: number
  newCount: number
  translationCount: number
  examplesCount: number
  replacedCount: number
  replacedExamplesCount: number
}>();

const fileInput = ref<HTMLInputElement>();
const message = ref<{ text: string, isError: boolean }>();

// Список меняют подпунктом бокового меню; сброс сообщения, поиска и сортировки привязан
// к самой смене списка.
watch(activeTab, (tab) => {
  message.value = undefined;
  searchQuery.value = "";
  // «Сначала с моим переводом» есть только у «Изучаю».
  if (sortMode.value === "ownFirst" && tab !== "learning") sortMode.value = "newest";
});

// Импорт принимает те же файлы, что расширение: обычный текст со словами для любого
// списка и JSON «слова с переводами» (lingotab-words) для списка «Изучаю».
async function onFileChosen(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  // Сбрасываем поле, чтобы тот же файл можно было выбрать повторно.
  input.value = "";
  if (!file) return;

  if (file.size > MAX_FILE_BYTES) {
    message.value = { text: t("import.tooBig"), isError: true };
    return;
  }

  const target = activeTab.value;
  const content = await file.text();
  const looksLikeJson = /^\s*(```|\{|\[)/.test(content);
  let entries: WordEntry[];
  let skipped = 0;

  if (looksLikeJson) {
    if (target !== "learning") {
      message.value = { text: t("import.jsonOnlyLearning"), isError: true };
      return;
    }
    try {
      const parsed = parseWordsFile(content);
      entries = parsed.words;
      skipped = parsed.skipped;
    }
    catch {
      message.value = { text: t("import.notLingoTab"), isError: true };
      return;
    }
  }
  else {
    entries = parseWordsText(content).map((word) => ({ word }));
  }

  if (!entries.length) {
    message.value = { text: t("import.noWords"), isError: true };
    return;
  }
  if (entries.length > MAX_WORDS) {
    message.value = { text: t("import.tooManyWords", { max: MAX_WORDS }), isError: true };
    return;
  }

  const existing = new Set(props.marks[target]);
  const translations: OwnTranslations = {};
  const examples: OwnExamples = {};
  for (const entry of entries) {
    if (entry.translation) translations[entry.word] = entry.translation;
    if (entry.examples?.length) examples[entry.word] = entry.examples;
  }

  // Ничего не записываем, пока пользователь не подтвердит импорт в окне предпросмотра.
  pendingImport.value = {
    target,
    titleKey: activeTabInfo.value.importTitleKey,
    words: entries.map(({ word }) => word),
    translations,
    examples,
    skipped,
    newCount: entries.filter(({ word }) => !existing.has(word)).length,
    translationCount: Object.keys(translations).length,
    examplesCount: Object.keys(examples).length,
    // Свои переводы и примеры, которые импорт заменит другими.
    replacedCount: Object.entries(translations).filter(([word, translation]) => {
      const current = props.ownTranslations[word];
      return current && current !== translation;
    }).length,
    replacedExamplesCount: Object.entries(examples).filter(([word, list]) => {
      const current = props.ownExamples[word];
      return current?.length && JSON.stringify(current) !== JSON.stringify(list);
    }).length,
  };
}

async function confirmImport() {
  const data = pendingImport.value;
  if (!data) return;
  pendingImport.value = undefined;

  try {
    await addWordMarks(data.words, data.target);
    // Как в расширении: перевод и примеры из файла заменяют уже существующие свои.
    if (data.translationCount) await addOwnTranslations(data.translations);
    if (data.examplesCount) await addOwnExamples(data.examples);
  }
  catch {
    message.value = undefined;
    emit("saveFailed");
    return;
  }

  emit("changed");
  const parts = [t("import.newWords", { count: data.newCount })];
  if (data.translationCount) parts.push(t("import.translations", { count: data.translationCount }));
  if (data.examplesCount) parts.push(t("import.withExamples", { count: data.examplesCount }));
  message.value = { text: parts.join(" "), isError: false };
}

// Запрос для ИИ-чата по словам из «Изучаю», которым не хватает своего перевода или примеров.
async function copyAiPrompt() {
  const untranslated = props.marks.learning.filter((word) => !ownTranslationOf(word));
  const withoutExamples = props.marks.learning.filter((word) => ownTranslationOf(word) && !props.ownExamples[word]?.length);
  const languageName = LANGUAGES.find(({ code }) => code === props.translationLanguage)?.lang ?? "Russian";
  await navigator.clipboard.writeText(buildLearningAiPrompt(untranslated, withoutExamples, languageName));
  message.value = {
    text: t("marks.aiPromptCopied", { count: untranslated.length + withoutExamples.length }),
    isError: false,
  };
}

async function exportFile(fileName: string, text: string) {
  try {
    const saved = await invoke<boolean>("export_text_file", { defaultName: fileName, text });
    if (saved) message.value = { text: t("export.saved"), isError: false };
  }
  catch {
    message.value = { text: t("export.failed"), isError: true };
  }
}

function exportText() {
  exportFile(activeTabInfo.value.fileName, props.marks[activeTab.value].join("\n"));
}

// В файл попадают только собственные переводы и примеры пользователя, а не кэш
// переводчиков и не Tatoeba, как в расширении.
function exportJson() {
  const entries = props.marks.learning.map((word) => {
    const entry: WordEntry = { word };
    const translation = ownTranslationOf(word);
    const examples = props.ownExamples[word];
    if (translation) entry.translation = translation;
    if (examples?.length) entry.examples = examples;
    return entry;
  });
  exportFile("lingotab-words.json", JSON.stringify(buildWordsFile(t("tab.learning"), entries), null, 2));
}
</script>

<template>
  <div class="marks">
    <!-- Шапка (макет «Мой список слов»): название списка и число слов, под ними пояснение,
         справа значки действий. Списки переключаются подпунктами бокового меню, поэтому
         вкладок на странице нет, а «Добавить слово» живёт в верхней полосе окна. -->
    <div class="marks__header">
      <div class="marks__title">
        <div class="marks__title-line">
          <h2 class="marks__name text-heading-32">{{ t(activeTabInfo.titleKey) }}</h2>
          <span class="marks__count text-body-16">{{ tc("marks.words", allWords.length) }}</span>
        </div>
        <p class="marks__hint text-body-13">{{ t(activeTabInfo.hintKey) }}</p>
      </div>

      <div class="marks__file-actions">
        <IconButton icon="import" :label="t('marks.import')" @click="fileInput?.click()" />
        <span class="marks__divider" />
        <IconButton icon="exportTxt" :label="t('marks.exportTxt')" :disabled="!allWords.length" @click="exportText" />
        <!-- .json и запрос для ИИ работают только со списком «Изучаю»; запрос доступен и при пустом
             списке: его можно скопировать и вписать слова вручную. -->
        <template v-if="activeTab === 'learning'">
          <IconButton icon="exportJson" :label="t('marks.exportJson')" :disabled="!allWords.length" @click="exportJson" />
          <span class="marks__divider" />
          <IconButton icon="ai" :label="t('marks.aiPrompt')" @click="copyAiPrompt" />
        </template>
        <input
          ref="fileInput"
          class="marks__file-input"
          type="file"
          :accept="activeTab === 'learning' ? '.txt,.json,text/plain,application/json' : '.txt,text/plain'"
          @change="onFileChosen"
        >
      </div>
    </div>

    <!-- Как в расширении: подсказка о режиме «Только изучаемые слова», пока он выключен и в списке
         есть слова. Стоит наверху, а не под списком, — под длинным списком её никто не увидит. -->
    <InfoTip v-if="activeTab === 'learning' && allWords.length && !learningOnly">
      {{ t("marks.learningOnlyTip") }}
      <template #action>
        <ActionButton @click="$emit('openSources')">{{ t("marks.openSources") }}</ActionButton>
      </template>
    </InfoTip>

    <p
      v-if="message"
      class="marks__message text-body-13"
      :class="{ 'marks__message--error': message.isError }"
    >
      {{ message.text }}
    </p>

    <template v-if="allWords.length">
      <div class="marks__filters">
        <SearchInput v-model="searchQuery" class="marks__search" :placeholder="t('search.inList')" />
        <Select v-model="sortMode" :options="sortOptions" :title="t('marks.sortTitle')" />
      </div>

      <!-- Список слов из расширения (shared/WordList): слово, под ним перевод, справа значки действий. -->
      <ul v-if="words.length" class="marks__list">
        <li v-for="word of words" :key="word" class="marks__row" @click="$emit('select', word)">
          <div class="marks__main">
            <span class="marks__word text-body-16">{{ word }}</span>
            <span v-if="ownTranslationOf(word)" class="marks__translation text-body-13">
              <svg class="marks__own-icon" viewBox="0 0 24 24" aria-hidden="true">
                <title>{{ t("common.ownTranslation") }}</title>
                <path fill="currentColor" d="M14.06 9.02l.92.92L5.92 19H5v-.92zM17.66 3c-.25 0-.51.1-.7.29l-1.83 1.83l3.75 3.75l1.83-1.83a.996.996 0 0 0 0-1.41l-2.34-2.34c-.2-.2-.45-.29-.71-.29m-3.6 3.19L3 17.25V21h3.75L17.81 9.94z" />
              </svg>
              {{ ownTranslationOf(word) }}
            </span>
            <span v-else-if="cachedTranslations[word]" class="marks__translation text-body-13">
              {{ cachedTranslations[word] }}
            </span>
          </div>

          <div class="marks__actions" @click.stop>
            <template v-if="activeTab === 'learning'">
              <button class="marks__action" :data-tip="t('action.editTranslation')" :aria-label="t('action.editTranslation')" @click="$emit('edit', word)">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M14.06 9.02l.92.92L5.92 19H5v-.92zM17.66 3c-.25 0-.51.1-.7.29l-1.83 1.83l3.75 3.75l1.83-1.83a.996.996 0 0 0 0-1.41l-2.34-2.34c-.2-.2-.45-.29-.71-.29m-3.6 3.19L3 17.25V21h3.75L17.81 9.94z" /></svg>
              </button>
              <button class="marks__action" :data-tip="t('action.markLearned')" :aria-label="t('action.markLearned')" @click="$emit('mark', word, 'learned')">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10s10-4.48 10-10S17.52 2 12 2m0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8s8 3.59 8 8s-3.59 8-8 8m4.59-12.42L10 14.17l-2.59-2.58L6 13l4 4l8-8z" /></svg>
              </button>
            </template>
            <button
              v-if="activeTab === 'learned'"
              class="marks__action"
              :data-tip="t('action.markLearning')"
              :aria-label="t('action.markLearning')"
              @click="$emit('mark', word, 'learning')"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 3L1 9l4 2.18v6L12 21l7-3.82v-6l2-1.09V17h2V9zm6.82 6L12 12.72L5.18 9L12 5.28zM17 15.99l-5 2.73l-5-2.73v-3.72L12 15l5-2.73z" /></svg>
            </button>
            <button
              v-if="activeTab !== 'ignored'"
              class="marks__action"
              :data-tip="t('action.ignore')"
              :aria-label="t('action.ignore')"
              @click="$emit('mark', word, 'ignored')"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 7c2.76 0 5 2.24 5 5c0 .65-.13 1.26-.36 1.83l2.92 2.92c1.51-1.26 2.7-2.89 3.43-4.75c-1.73-4.39-6-7.5-11-7.5c-1.4 0-2.74.25-3.98.7l2.16 2.16C10.74 7.13 11.35 7 12 7M2 4.27l2.28 2.28l.46.46A11.8 11.8 0 0 0 1 12c1.73 4.39 6 7.5 11 7.5c1.55 0 3.03-.3 4.38-.84l.42.42L19.73 22L21 20.73L3.27 3zM7.53 9.8l1.55 1.55c-.05.21-.08.43-.08.65c0 1.66 1.34 3 3 3c.22 0 .44-.03.65-.08l1.55 1.55c-.67.33-1.41.53-2.2.53c-2.76 0-5-2.24-5-5c0-.79.2-1.53.53-2.2m4.31-.78l3.15 3.15l.02-.16c0-1.66-1.34-3-3-3z" /></svg>
            </button>
            <button
              class="marks__action"
              :data-tip="activeTab === 'ignored' ? t('action.restore') : t('action.remove')"
              :aria-label="activeTab === 'ignored' ? t('action.restore') : t('action.remove')"
              @click="$emit('mark', word, 'none')"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M7 11v2h10v-2zm5-9C6.48 2 2 6.48 2 12s4.48 10 10 10s10-4.48 10-10S17.52 2 12 2m0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8s8 3.59 8 8s-3.59 8-8 8" /></svg>
            </button>
          </div>
        </li>
      </ul>
      <p v-else class="marks__empty text-body-13">{{ t("common.noMatch") }}</p>
    </template>

    <!-- Пустой список. У «Изучаю» — подсказка с кнопкой, как в расширении. -->
    <EmptyState
      v-else-if="activeTab === 'learning'"
      icon="bookmarkAdd"
      :title="t('marks.emptyLearningTitle')"
      :text="t('marks.emptyLearningText')"
    >
      <PrimaryButton @click="$emit('edit', '')">
        <Icon name="plus" class="marks__plus" />
        {{ t("marks.addWord") }}
      </PrimaryButton>
    </EmptyState>
    <EmptyState v-else :icon="activeTab === 'learned' ? 'checkCircle' : 'eyeOff'" :text="t('common.empty')" />

    <!-- Перед импортом показывается, что именно изменится, и нужно подтверждение, как в расширении. -->
    <Modal
      :model-value="!!pendingImport"
      :title="pendingImport ? t(pendingImport.titleKey) : ''"
      max-width="420px"
      @update:model-value="pendingImport = undefined"
    >
      <template v-if="pendingImport">
        <div class="marks__preview text-body-13">
          <p class="marks__preview-main text-body-16">{{ t("import.found", { count: pendingImport.words.length }) }}</p>
          <p>{{ t("import.previewNew", { count: pendingImport.newCount }) }}</p>
          <p v-if="pendingImport.translationCount">{{ t("import.previewTranslations", { count: pendingImport.translationCount }) }}</p>
          <p v-if="pendingImport.replacedCount" class="marks__preview-warning">{{ t("import.previewReplaced", { count: pendingImport.replacedCount }) }}</p>
          <p v-if="pendingImport.examplesCount">{{ t("import.previewExamples", { count: pendingImport.examplesCount }) }}</p>
          <p v-if="pendingImport.replacedExamplesCount" class="marks__preview-warning">{{ t("import.previewReplacedExamples", { count: pendingImport.replacedExamplesCount }) }}</p>
          <p v-if="pendingImport.skipped">{{ t("import.previewSkipped", { count: pendingImport.skipped }) }}</p>
        </div>
        <div class="marks__preview-footer">
          <ActionButton @click="pendingImport = undefined">{{ t("editWord.cancel") }}</ActionButton>
          <PrimaryButton @click="confirmImport">{{ t("import.confirm") }}</PrimaryButton>
        </div>
      </template>
    </Modal>
  </div>
</template>

<style scoped>
/* Страница занимает всю высоту окна, чтобы пустой список стоял по центру оставшегося места. */
.marks {
  display: flex;
  flex-direction: column;
  flex: 1;
  gap: 16px;
}

.marks__header {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.marks__title {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
  min-width: 0;
}

.marks__title-line {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

.marks__name {
  margin: 0;
}

.marks__count {
  color: var(--text-tertiary);
}

.marks__hint,
.marks__empty,
.marks__message {
  margin: 0;
  color: var(--text-secondary);
}

/* Значки действий: импорт | экспорт .txt, экспорт .json | запрос для ИИ. */
.marks__file-actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.marks__divider {
  width: 1px;
  height: 20px;
  background: var(--overlay-strong);
}

.marks__plus {
  width: 16px;
  height: 16px;
}

.marks__file-input {
  display: none;
}

.marks__message {
  color: var(--success-color);
}
.marks__message--error {
  color: var(--error-color);
}

.marks__preview {
  display: flex;
  flex-direction: column;
  gap: 6px;
  color: var(--text-secondary);
}
.marks__preview p {
  margin: 0;
}
.marks__preview-main {
  color: var(--color);
}
/* Строки о том, что импорт затрёт уже существующие свои переводы или примеры. */
.marks__preview-warning {
  color: var(--error-color);
}

.marks__preview-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.marks__filters {
  display: flex;
  align-items: center;
  gap: 10px;
}

.marks__search {
  flex: 1;
}

/* Строки списка перенесены из расширения (shared/WordList/WordList.vue). */
.marks__list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.marks__row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px;
  border-radius: 4px;
  cursor: pointer;
}
.marks__row:hover {
  background-color: var(--overlay-weak);
}

.marks__main {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}

.marks__word {
  color: var(--color);
  text-transform: capitalize;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Перевод под словом всегда серый; свой перевод отмечен карандашом акцентного цвета. */
.marks__translation {
  color: var(--text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.marks__own-icon {
  display: inline-block;
  width: 12px;
  height: 12px;
  margin-right: 2px;
  vertical-align: -1px;
  color: var(--accent-color-hover);
}

/* Значки у слова видны только у строки под курсором (или с фокусом клавиатуры): список спокойнее. */
.marks__actions {
  display: flex;
  align-items: center;
  flex-shrink: 0;
  gap: 12px;
  opacity: 0;
  transition: opacity 0.12s ease-in-out;
}
.marks__row:hover .marks__actions,
.marks__row:focus-within .marks__actions {
  opacity: 1;
}

/* Кнопка-значок из расширения (WordList/ActionButton.vue). */
.marks__action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: none;
  background-color: transparent;
  color: var(--text-secondary);
  transition: color ease-in-out 0.1s;
}
.marks__action:hover {
  color: var(--color);
}
.marks__action svg {
  width: 18px;
  height: 18px;
}
</style>
