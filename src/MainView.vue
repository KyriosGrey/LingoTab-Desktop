<script setup lang="ts">
// Главное окно: боковое меню слева, верхняя полоса с поиском, «Добавить слово» и кнопками окна
// (своя рамка вместо системной), справа содержимое выбранной страницы.
// Здесь же живёт всё общее состояние окна.
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import ActionButton from "./components/ActionButton.vue";
import Icon from "./components/Icon.vue";
import SearchInput from "./components/SearchInput.vue";
import TranslateFailureBanner from "./components/TranslateFailureBanner.vue";
import PauseBanner from "./components/PauseBanner.vue";
import Sidebar, { type SidebarGroup, type SidebarItem } from "./components/Sidebar.vue";
import { refreshUiLanguage, t, type MessageKey } from "./i18n";
import FirstRunDialog from "./components/FirstRunDialog.vue";
import { checkForUpdatesInBackground, updateStatus } from "./updates";
import { invoke } from "@tauri-apps/api/core";
import EditWordModal from "./EditWordModal.vue";
import HistoryView from "./HistoryView.vue";
import SentencesView from "./SentencesView.vue";
import DialogsView, { type DialogsTab } from "./DialogsView.vue";
import { getWordMarks, setWordMark, type WordMark, type WordMarks } from "./marks";
import MarksView from "./MarksView.vue";
import { getSettings, setSettings, type Settings } from "./settings";
import { applyTheme } from "./theme";
import SettingsView from "./SettingsView.vue";
import SourcesView from "./SourcesView.vue";
import UpdatesView from "./UpdatesView.vue";
import {
  loadOwnExamples,
  loadOwnTranslations,
  loadUserLists,
  type OwnExamples,
  type OwnTranslations,
  type UserList,
} from "./userLists";
import { addToHistory, getHistory, pickRandomWord } from "./words";
import WordView, { type SpoilerMode } from "./WordView.vue";

type Page = "word" | "marks" | "sentences" | "dialogs" | "history" | "sources" | "settings" | "updates";

const appWindow = getCurrentWindow();

// Здесь ключи, а не готовый текст: текст берётся через t() при отрисовке,
// поэтому смена языка сразу меняет и меню, и заголовок страницы.
const PAGE_TITLE_KEYS: Record<Page, MessageKey> = {
  word: "nav.word",
  marks: "nav.marks",
  sentences: "nav.sentences",
  dialogs: "nav.dialogs",
  history: "nav.history",
  sources: "nav.sources",
  settings: "nav.settings",
  updates: "nav.updates",
};

// Слово приходит в адресе окна, а если окно уже открыто — событием от карточки.
const startParams = new URLSearchParams(window.location.search);
const word = ref(startParams.get("word") ?? "");
// Что спрятано под спойлером на странице «Слово». id меняется при каждом новом показе слова,
// чтобы страница заново закрыла спойлер, даже если слово то же самое.
const spoiler = ref<{ mode: SpoilerMode, id: number }>({ mode: spoilerFrom(startParams.get("spoiler")), id: 0 });

function spoilerFrom(value: string | null): SpoilerMode {
  return value === "word" || value === "translation" ? value : "none";
}

// Спойлер ставится только словам, которые человек ещё не видел: «Дальше», «Случайное слово»
// и слово с нераскрытой карточки. Слово из поиска, списков и истории он выбрал сам — его не прячем.
function setWord(next: string, mode: SpoilerMode) {
  word.value = next;
  spoiler.value = { mode, id: spoiler.value.id + 1 };
}
// Окно открывается на слове, а из карточки-предложения («Подробнее») — на странице «Предложения».
const activePage = ref<Page>(new URLSearchParams(window.location.search).get("page") === "sentences" ? "sentences" : "word");
// Какая вкладка открыта на странице «Предложения» и счётчики для её подпунктов в меню.
const sentencesTab = ref<"practice" | "packs">("practice");
const sentencesCounts = ref<{ progress?: string, packs?: number }>({});
// Какая вкладка открыта на странице «Диалоги».
const dialogsTab = ref<DialogsTab>("talk");
const settings = ref<Settings>();
const history = ref<string[]>([]);
const userLists = ref<UserList[]>([]);
const ownTranslations = ref<OwnTranslations>({});
const ownExamples = ref<OwnExamples>({});
const marks = ref<WordMarks>({ learning: [], learned: [], ignored: [] });
// Окно правки слова. Пустое editedWord — режим «Добавить слово».
const isEditOpen = ref(false);
const editedWord = ref("");
// Запись в папку программы не удалась (например, папка только для чтения).
const saveFailed = ref(false);
const searchText = ref("");
const contentEl = ref<HTMLElement>();
// Какой из трёх списков открыт на странице «Мои слова».
const marksTab = ref<WordMark>("learning");
// Раздел страницы, до которого сейчас докручено содержимое (для страниц с разделами).
const visibleSection = ref("");

// Меню: всё, чем пользуются, одним списком; «Настройки» и «История обновлений» — внизу.
const sidebarGroups = computed<SidebarGroup[]>(() => [
  {
    items: [
      { key: "word", title: t(PAGE_TITLE_KEYS.word), icon: "word" },
      {
        key: "marks",
        title: t(PAGE_TITLE_KEYS.marks),
        icon: "marks",
        badge: marks.value.learning.length,
        children: [
          { key: "learning", title: t("tab.learning"), badge: marks.value.learning.length },
          { key: "learned", title: t("tab.learned"), badge: marks.value.learned.length },
          { key: "ignored", title: t("tab.ignored"), badge: marks.value.ignored.length },
        ],
      },
      {
        key: "sentences",
        title: t(PAGE_TITLE_KEYS.sentences),
        icon: "sentences",
        children: [
          { key: "practice", title: t("sub.practice"), badge: sentencesCounts.value.progress },
          { key: "packs", title: t("sub.packs"), badge: sentencesCounts.value.packs },
        ],
      },
      {
        key: "dialogs",
        title: t(PAGE_TITLE_KEYS.dialogs),
        icon: "dialogs",
        children: [
          { key: "talk", title: t("sub.talk") },
          { key: "chat", title: t("sub.chat") },
          { key: "settings", title: t("sub.dialogSettings") },
        ],
      },
      { key: "history", title: t(PAGE_TITLE_KEYS.history), icon: "history" },
      {
        key: "sources",
        title: t(PAGE_TITLE_KEYS.sources),
        icon: "sources",
        children: [
          { key: "mode", title: t("sub.mode") },
          { key: "builtin", title: t("sub.builtin") },
          { key: "own", title: t("sub.own") },
        ],
      },
    ],
  },
]);
const sidebarFooterItems = computed<SidebarItem[]>(() => [
  {
    key: "settings",
    title: t(PAGE_TITLE_KEYS.settings),
    icon: "settings",
    children: [
      { key: "schedule", title: t("sub.schedule") },
      { key: "content", title: t("sub.content") },
      { key: "cardLook", title: t("sub.cardLook") },
      { key: "translation", title: t("sub.translation") },
      { key: "program", title: t("sub.program") },
    ],
  },
  { key: "updates", title: t(PAGE_TITLE_KEYS.updates), icon: "updates", dot: updateStatus.value === "available" },
]);

// При переходе на другую страницу она открывается с начала, а не с места прокрутки прошлой.
watch(activePage, async () => {
  await nextTick();
  contentEl.value?.scrollTo({ top: 0 });
  updateVisibleSection();
});

// Подпункт бокового меню. У «Моих слов» он переключает список, у страниц с разделами
// прокручивает содержимое к нужному разделу.
const activeChild = computed(() => {
  if (activePage.value === "marks") return marksTab.value;
  if (activePage.value === "sentences") return sentencesTab.value;
  if (activePage.value === "dialogs") return dialogsTab.value;
  return visibleSection.value;
});

function sectionElements() {
  return [...(contentEl.value?.querySelectorAll<HTMLElement>("[data-section]") ?? [])];
}

// Положение раздела относительно начала прокручиваемого содержимого.
function sectionTop(element: HTMLElement) {
  const content = contentEl.value!;
  return element.getBoundingClientRect().top - content.getBoundingClientRect().top + content.scrollTop;
}

// Отмечает в меню раздел, который сейчас наверху видимой области. У конца страницы
// отмечается последний раздел: до его начала может быть невозможно докрутить.
function updateVisibleSection() {
  const content = contentEl.value;
  const sections = sectionElements();
  if (!content || !sections.length) {
    visibleSection.value = "";
    return;
  }
  const atBottom = content.scrollTop + content.clientHeight >= content.scrollHeight - 4;
  const current = atBottom
    ? sections[sections.length - 1]
    : sections.filter((element) => sectionTop(element) <= content.scrollTop + 80).pop() ?? sections[0];
  visibleSection.value = current.dataset.section ?? "";
}

function onSelectChild(page: string, child: string) {
  if (page === "marks") {
    marksTab.value = child as WordMark;
    return;
  }
  if (page === "sentences") {
    sentencesTab.value = child as "practice" | "packs";
    return;
  }
  if (page === "dialogs") {
    dialogsTab.value = child as DialogsTab;
    return;
  }
  const target = sectionElements().find((element) => element.dataset.section === child);
  if (target) contentEl.value?.scrollTo({ top: sectionTop(target) - 24, behavior: "smooth" });
}

// Каждое изменение сразу записывается в файл настроек.
function update<K extends keyof Settings>(key: K, value: Settings[K]) {
  if (!settings.value) return;
  settings.value[key] = value;
  // Тема меняется сразу, не дожидаясь записи файла.
  if (key === "theme") applyTheme(settings.value.theme);
  setSettings(settings.value).then(
    () => {
      saveFailed.value = false;
      // Какой язык показывать, решает ядро, поэтому после смены настройки спрашиваем его заново.
      if (key === "uiLanguage") refreshUiLanguage();
    },
    () => (saveFailed.value = true),
  );
}

async function loadHistory() {
  history.value = await getHistory();
  // Если слово не передали, на странице «Слово» показываем последнее из истории.
  if (!word.value && history.value.length)
    word.value = history.value[0];
}

// Показывает слово на странице «Слово» и записывает его в историю, как в расширении.
async function showWord(next: string, mode: SpoilerMode = "none") {
  setWord(next, mode);
  activePage.value = "word";
  await addToHistory(next);
  loadHistory();
}

// Поиск открывает любое слово, даже если его нет в списках.
function onSearch() {
  const query = searchText.value.trim().toLowerCase();
  if (!query) return;
  searchText.value = "";
  showWord(query);
}

// Кнопка «Дальше» на странице слова: следующее случайное слово по тем же правилам, что у карточки.
function showRandomWord() {
  if (!settings.value) return;
  const next = pickRandomWord(settings.value, userLists.value, marks.value, word.value);
  const mode: SpoilerMode = settings.value.hideUnderSpoiler ? (Math.random() < 0.5 ? "word" : "translation") : "none";
  if (next) showWord(next, mode);
}

// Слово из списка или истории просто открывается: в истории оно уже есть или там не нужно.
function openWord(selected: string) {
  setWord(selected, "none");
  activePage.value = "word";
}

// Отметки, собственные переводы и примеры меняются вместе (импорт в «Изучаю», окно правки),
// поэтому и читаются вместе.
async function loadMarks() {
  [marks.value, ownTranslations.value, ownExamples.value] = await Promise.all([
    getWordMarks(),
    loadOwnTranslations(),
    loadOwnExamples(),
  ]);
}

async function onMark(markedWord: string, mark: WordMark | "none") {
  try {
    marks.value = await setWordMark(markedWord, mark);
    saveFailed.value = false;
  }
  catch {
    saveFailed.value = true;
  }
}

// «Понятно» (или Esc) — через секунду придёт первая карточка; «В настройки» — открыть настройки.
function onFirstRunDone(how: "ok" | "settings") {
  update("onboardingDone", true);
  if (how === "ok") invoke("show_first_card");
  else activePage.value = "settings";
}

function openEditWord(target: string) {
  editedWord.value = target.toLowerCase();
  isEditOpen.value = true;
}

// Окно правки само записывает изменения; здесь остаётся перечитать их с диска.
async function onWordSaved(savedWord: string, oldWord: string) {
  saveFailed.value = false;
  await loadMarks();
  // Если переименовали слово, открытое на странице «Слово», показываем его под новым именем.
  if (oldWord && oldWord !== savedWord && word.value.toLowerCase() === oldWord)
    word.value = savedWord;
}

async function reloadUserLists() {
  userLists.value = await loadUserLists();
}

onMounted(async () => {
  // Новая версия программы: не чаще раза в сутки, тихо (updates.ts).
  checkForUpdatesInBackground();
  // Место карточки меняется мимо этого окна (трей, сама карточка): перечитываем настройки,
  // иначе следующее сохранение отсюда затёрло бы новое место старым значением.
  listen("settings-changed", async () => {
    settings.value = await getSettings();
  });
  // Карточка показала слово. Страница «Изучение слов» без слова (например, сразу после окна
  // первого запуска) подхватывает его; слово, которое человек уже смотрит, не трогаем.
  listen<string>("history-changed", async (event) => {
    history.value = await getHistory();
    if (!word.value && event.payload) word.value = event.payload;
  });
  listen<string>("show-page", (event) => {
    if (event.payload === "sentences") {
      sentencesTab.value = "practice";
      activePage.value = "sentences";
    }
  });
  // Ядро присылает то же, что в адресе окна: word=…[&spoiler=word|translation].
  listen<string>("show-word", (event) => {
    const params = new URLSearchParams(event.payload);
    const next = params.get("word");
    if (next) {
      setWord(next, spoilerFrom(params.get("spoiler")));
      activePage.value = "word";
    }
    loadHistory();
  });
  // Пока окно было в фоне, карточка могла пополнить историю и отметки, а в папку списков могли положить файл.
  getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (focused) {
      loadHistory();
      reloadUserLists();
      loadMarks();
    }
  });

  await Promise.all([reloadUserLists(), loadMarks()]);
  settings.value = await getSettings();
  loadHistory();
});
</script>

<template>
  <div v-if="settings" class="shell">
    <Sidebar
      :groups="sidebarGroups"
      :footer-items="sidebarFooterItems"
      :active="activePage"
      :active-child="activeChild"
      :collapsed="settings.sidebarCollapsed"
      @select="activePage = $event as Page"
      @select-child="onSelectChild"
      @update:collapsed="update('sidebarCollapsed', $event)"
    />

    <div class="shell__main">
      <!-- Верхняя полоса заменяет системный заголовок окна: за пустое место окно тащат,
           двойной щелчок разворачивает его (атрибут data-tauri-drag-region). -->
      <header class="shell__topbar" data-tauri-drag-region>
        <div class="shell__tools">
          <form class="shell__search" @submit.prevent="onSearch">
            <SearchInput v-model="searchText" :placeholder="t('search.placeholder')" />
          </form>
          <ActionButton @click="openEditWord('')">{{ t("marks.addWord") }}</ActionButton>
        </div>

        <div class="shell__window-buttons">
          <button class="shell__window-button" data-tip-pos="bottom" :data-tip="t('window.minimize')" :aria-label="t('window.minimize')" @click="appWindow.minimize()">
            <Icon name="windowMinimize" />
          </button>
          <button class="shell__window-button" data-tip-pos="bottom" :data-tip="t('window.maximize')" :aria-label="t('window.maximize')" @click="appWindow.toggleMaximize()">
            <Icon name="windowMaximize" />
          </button>
          <button class="shell__window-button shell__window-button--close" data-tip-pos="bottom" data-tip-align="end" :data-tip="t('window.close')" :aria-label="t('window.close')" @click="appWindow.close()">
            <Icon name="windowClose" />
          </button>
        </div>
      </header>

      <PauseBanner />
      <TranslateFailureBanner />

      <div ref="contentEl" class="shell__content tiny-scrollbar" @scroll.passive="updateVisibleSection">
        <div class="shell__page">
          <p v-if="saveFailed" class="shell__save-error text-body-13">
            {{ t("error.saveFailed") }}
          </p>

          <WordView
            v-if="activePage === 'word'"
            :word="word"
            :spoiler="spoiler"
            :settings="settings"
            :user-lists="userLists"
            :own-translations="ownTranslations"
            :own-examples="ownExamples"
            :marks="marks"
            @mark="onMark"
            @edit="openEditWord"
            @next="showRandomWord"
          />

          <MarksView
            v-else-if="activePage === 'marks'"
            :tab="marksTab"
            :learning-only="settings.learningOnly"
            :marks="marks"
            :user-lists="userLists"
            :own-translations="ownTranslations"
            :own-examples="ownExamples"
            :translation-language="settings.translationLanguage"
            @mark="onMark"
            @select="openWord"
            @edit="openEditWord"
            @open-sources="activePage = 'sources'"
            @changed="loadMarks"
            @save-failed="saveFailed = true"
          />

          <SentencesView
            v-else-if="activePage === 'sentences'"
            v-model:tab="sentencesTab"
            :settings="settings"
            @counts="(progress, packs) => (sentencesCounts = { progress, packs })"
            @update="(key, value) => update(key, value as never)"
            @save-failed="saveFailed = true"
          />

          <DialogsView
            v-else-if="activePage === 'dialogs'"
            v-model:tab="dialogsTab"
            :settings="settings"
            @update="(key, value) => update(key, value as never)"
          />

          <HistoryView
            v-else-if="activePage === 'history'"
            :history="history"
            :user-lists="userLists"
            :own-translations="ownTranslations"
            :translation-language="settings.translationLanguage"
            @select="openWord"
          />

          <SourcesView
            v-else-if="activePage === 'sources'"
            :settings="settings"
            :user-lists="userLists"
            :learning-count="marks.learning.length"
            @update="(key, value) => update(key, value as never)"
            @lists-changed="reloadUserLists"
            @save-failed="saveFailed = true"
          />

          <SettingsView
            v-else-if="activePage === 'settings'"
            :settings="settings"
            @update="(key, value) => update(key, value as never)"
          />

          <UpdatesView v-else />
        </div>
      </div>
    </div>

    <!-- Окно первого запуска: один раз у новой установки. -->
    <FirstRunDialog
      v-if="!settings.onboardingDone"
      :settings="settings"
      @update="(key, value) => update(key, value as never)"
      @done="onFirstRunDone"
    />

    <EditWordModal
      v-model="isEditOpen"
      :edited-word="editedWord"
      :marks="marks"
      :user-lists="userLists"
      :own-translations="ownTranslations"
      :own-examples="ownExamples"
      :translation-language="settings.translationLanguage"
      @saved="onWordSaved"
      @save-failed="saveFailed = true"
    />
  </div>
</template>

<style scoped>
.shell {
  display: flex;
  height: 100%;
  background: var(--window-color);
}

.shell__main {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}

/* Отступ слева 56 — такой же, как у содержимого страниц, чтобы поиск стоял ровно над ним. */
.shell__topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  flex-shrink: 0;
  height: 60px;
  padding: 0 16px 0 56px;
  border-bottom: 1px solid var(--overlay-weak);
}

.shell__tools {
  display: flex;
  align-items: center;
  gap: 12px;
}

.shell__search {
  width: 260px;
}

/* Кнопки окна: значки 16, между ними 20, как в макете. */
.shell__window-buttons {
  display: flex;
  gap: 4px;
}

.shell__window-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--text-secondary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.shell__window-button svg {
  width: 16px;
  height: 16px;
}
.shell__window-button:hover {
  background: var(--overlay-weak);
  color: var(--color);
}
.shell__window-button--close:hover {
  background: var(--error-tint);
  color: var(--error-color);
}

.shell__content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  /* Страница прокручивается только по вертикали: всплывающая подсказка у края
     не должна на миг вызывать горизонтальную полосу прокрутки. */
  overflow-x: hidden;
}

/* Содержимое начинается от левого края с тем же отступом 56, что у поиска в верхней полосе.
   На широком окне колонка не растягивается бесконечно. */
.shell__page {
  max-width: 920px;
  min-height: 100%;
  padding: 34px 56px 48px;
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.shell__save-error {
  margin: 0;
  padding: 12px 16px;
  border-radius: 8px;
  color: var(--error-color);
  background: var(--error-tint);
  border: 1px solid var(--error-border);
}
</style>
