<script setup lang="ts">
// Страница «Настройки»: как ведёт себя карточка и откуда берутся перевод и значения.
// Выбор списков слов вынесен на отдельную страницу «Источники слов».
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import kofiButton from "./assets/support_me_on_kofi_red.png";
import ActionButton from "./components/ActionButton.vue";
import NumberField from "./components/NumberField.vue";
import Section from "./components/Section.vue";
import Select from "./components/Select.vue";
import SettingsGroup from "./components/SettingsGroup.vue";
import StepSlider from "./components/StepSlider.vue";
import Toggle from "./components/Toggle.vue";
import LANGUAGES from "./data/googleTranslateLanguages";
import { t, UI_LANGUAGES, type MessageKey } from "./i18n";
import type { Settings } from "./settings";

defineProps<{
  settings: Settings
}>();

const emit = defineEmits<{
  update: [key: keyof Settings, value: Settings[keyof Settings]]
}>();

function update<K extends keyof Settings>(key: K, value: Settings[K]) {
  emit("update", key, value);
}

// Списки вариантов считаются при отрисовке, чтобы их подписи менялись вместе с языком интерфейса.
const clickActionOptions = computed(() => [
  { value: "double", text: t("settings.clickDouble") },
  { value: "single", text: t("settings.clickSingle") },
  { value: "none", text: t("settings.clickNone") },
]);
// Как в расширении: отдельная фраза на каждое число, потому что в русском и других
// славянских языках форма слова зависит от числа. Не «упрощать» до одной фразы с числом.
const repetitionOptions = computed(() => [
  { value: 0, text: t("repetition.off") },
  { value: 1, text: t("repetition.every1") },
  { value: 2, text: t("repetition.every2") },
  { value: 3, text: t("repetition.every3") },
  { value: 4, text: t("repetition.every4") },
  { value: 5, text: t("repetition.every5") },
  { value: 10, text: t("repetition.every10") },
  { value: 20, text: t("repetition.every20") },
]);
// Как и у повторения, отдельная фраза на каждое число.
const animationOptions = computed(() => [
  { value: "slide-up", text: t("animation.slideUp") },
  { value: "slide-side", text: t("animation.slideSide") },
  { value: "fade", text: t("animation.fade") },
  { value: "pop", text: t("animation.pop") },
  { value: "none", text: t("animation.none") },
]);
const sentenceEveryOptions = computed(() => [
  { value: 0, text: t("repetition.off") },
  { value: 2, text: t("sentenceEvery.every2") },
  { value: 3, text: t("sentenceEvery.every3") },
  { value: 4, text: t("sentenceEvery.every4") },
  { value: 5, text: t("sentenceEvery.every5") },
  { value: 10, text: t("sentenceEvery.every10") },
]);
const dictionarySourceOptions = computed(() => [
  { value: "auto", text: t("settings.dictionaryAuto") },
  { value: "wiktionary", text: "Wiktionary" },
  { value: "dictionaryapi", text: "Free Dictionary API" },
]);
// Список строится из реестра переводов: язык, добавленный в src/i18n, появится здесь сам.
const themeOptions = computed(() => [
  { value: "auto", text: t("theme.auto") },
  { value: "dark", text: t("theme.dark") },
  { value: "light", text: t("theme.light") },
]);
const uiLanguageOptions = computed(() => [
  { value: "auto", text: t("settings.uiLanguageAuto") },
  ...UI_LANGUAGES.map(({ code, name }) => ({ value: code, text: name })),
]);
const LANGUAGE_OPTIONS = LANGUAGES.map(({ code, lang }) => ({ value: code, text: lang }));

// Что лежит в папке с данными. Список должен совпадать с тем, что реально пишет ядро
// (src-tauri/src/lib.rs) и с разделом «Папка данных» в ARCHITECTURE.md.
const DATA_FILES: {
  titleKey: MessageKey
  noteKey: MessageKey
  files: { name: string, textKey: MessageKey }[]
}[] = [
  {
    titleKey: "files.yoursTitle",
    noteKey: "files.yoursNote",
    files: [
      { name: "settings.json", textKey: "files.settings" },
      { name: "marks.json", textKey: "files.marks" },
      { name: "own-translations.json", textKey: "files.ownTranslations" },
      { name: "own-examples.json", textKey: "files.ownExamples" },
      { name: "lists\\", textKey: "files.lists" },
      { name: "history.json", textKey: "files.history" },
      { name: "packs\\", textKey: "files.packs" },
      { name: "sentence-progress.json", textKey: "files.sentenceProgress" },
    ],
  },
  {
    titleKey: "files.cachedTitle",
    noteKey: "files.cachedNote",
    files: [
      { name: "translation-cache.json", textKey: "files.translationCache" },
      { name: "examples-cache.json", textKey: "files.examplesCache" },
      { name: "definitions\\", textKey: "files.definitions" },
    ],
  },
  {
    titleKey: "files.serviceTitle",
    noteKey: "files.serviceNote",
    files: [
      { name: "webview\\", textKey: "files.webview" },
    ],
  },
];

const KOFI_URL = "https://ko-fi.com/kyriosgrey";

const dataFolder = ref("");
// Блок «Тонкая настройка» в группе «Расписание» по умолчанию свёрнут.
const fineTuningOpen = ref(false);
// Автозапуск хранится не в настройках, а в самой Windows: читаем его оттуда.
const autostart = ref(false);
const autostartFailed = ref(false);

async function setAutostart(enabled: boolean) {
  autostartFailed.value = false;
  try {
    await invoke("set_autostart", { enabled });
  } catch {
    autostartFailed.value = true;
  }
  autostart.value = await invoke<boolean>("get_autostart");
}

onMounted(async () => {
  dataFolder.value = await invoke<string>("get_data_folder");
  autostart.value = await invoke<boolean>("get_autostart");
});

function changeCardPosition() {
  invoke("start_card_positioning");
}

function resetCardPosition() {
  invoke("reset_card_position");
}

function openDataFolder() {
  invoke("open_data_folder");
}
</script>

<template>
  <div class="page">
    <SettingsGroup data-section="schedule" :title="t('sub.schedule')" :description="t('settings.scheduleDescription')">
      <Section
        :title="t('settings.intervalTitle')"
        :description="t('settings.intervalDescription')"
      >
        <template #bar>
          <NumberField
            :model-value="settings.cardIntervalMinutes"
            :min="1"
            :max="1440"
            :unit="t('unit.minutes')"
            @update:model-value="update('cardIntervalMinutes', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.visibleTitle')"
        :description="t('settings.visibleDescription')"
      >
        <template #bar>
          <NumberField
            :model-value="settings.cardVisibleSeconds"
            :min="1"
            :max="120"
            :unit="t('unit.seconds')"
            @update:model-value="update('cardVisibleSeconds', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.sentenceVisibleTitle')"
        :description="t('settings.sentenceVisibleDescription')"
      >
        <template #bar>
          <NumberField
            :model-value="settings.sentenceVisibleSeconds"
            :min="1"
            :max="120"
            :unit="t('unit.seconds')"
            @update:model-value="update('sentenceVisibleSeconds', $event)"
          />
        </template>
      </Section>

      <!-- Тонкая настройка: редкие задержки, спрятаны рядом с временем на экране. -->
      <button type="button" class="fine-toggle text-body-13" :aria-expanded="fineTuningOpen" @click="fineTuningOpen = !fineTuningOpen">
        {{ t("settings.fineTuning") }}
        <span class="fine-toggle__chevron" :class="{ 'fine-toggle__chevron--open': fineTuningOpen }" />
      </button>
      <template v-if="fineTuningOpen">
      <Section
        :title="t('settings.leaveDelayTitle')"
        :description="t('settings.leaveDelayDescription')"
      >
        <template #bar>
          <NumberField
            :model-value="settings.hideAfterLeaveMs"
            :min="0"
            :max="60000"
            :step="100"
            :unit="t('unit.milliseconds')"
            @update:model-value="update('hideAfterLeaveMs', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.giveTimeTitle')"
        :description="t('settings.giveTimeDescription')"
      >
        <template #bar>
          <Toggle
            :model-value="settings.restartTimerAfterReveal"
            @update:model-value="update('restartTimerAfterReveal', $event)"
          />
        </template>
      </Section>
      </template>
    </SettingsGroup>

    <SettingsGroup data-section="content" :title="t('sub.content')" :description="t('settings.contentDescription')">
      <Section
        :title="t('settings.sentenceEveryTitle')"
        :description="t('settings.sentenceEveryDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.sentenceEvery"
            :options="sentenceEveryOptions"
            @update:model-value="update('sentenceEvery', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.repetitionTitle')"
        :description="t('settings.repetitionDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.repetitionFrequency"
            :options="repetitionOptions"
            @update:model-value="update('repetitionFrequency', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.spoilerTitle')"
        :description="t('settings.spoilerDescription')"
      >
        <template #bar>
          <Toggle
            :model-value="settings.hideUnderSpoiler"
            @update:model-value="update('hideUnderSpoiler', $event)"
          />
        </template>
      </Section>
    </SettingsGroup>

    <SettingsGroup data-section="cardLook" :title="t('sub.cardLook')" :description="t('settings.cardLookDescription')">
      <Section
        :title="t('position.title')"
        :description="`${t('settings.positionDescription')} ${settings.cardPosition ? t('settings.positionCustom') : t('settings.positionDefault')}`"
      >
        <template #bar>
          <div class="position-actions">
            <ActionButton :disabled="!settings.cardPosition" @click="resetCardPosition">
              {{ t("position.reset") }}
            </ActionButton>
            <ActionButton @click="changeCardPosition">
              {{ t("settings.positionChange") }}
            </ActionButton>
          </div>
        </template>
      </Section>

      <Section
        :title="t('settings.animationTitle')"
        :description="t('settings.animationDescription')"
      >
        <template #bar>
          <div class="position-actions">
            <Select
              :model-value="settings.cardAnimation"
              :options="animationOptions"
              @update:model-value="update('cardAnimation', $event)"
            />
            <!-- Показывает карточку прямо сейчас с выбранной анимацией. -->
            <ActionButton @click="invoke('test_card')">{{ t("animation.test") }}</ActionButton>
          </div>
        </template>
      </Section>

      <Section
        :title="t('settings.cardScaleTitle')"
        :description="t('settings.cardScaleDescription')"
      >
        <template #bar>
          <StepSlider
            :model-value="settings.cardScale"
            :min="70"
            :max="150"
            :step="10"
            :unit="t('unit.percent')"
            :label="t('settings.cardScaleTitle')"
            @update:model-value="update('cardScale', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.clickTitle')"
        :description="t('settings.clickDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.cardClickAction"
            :options="clickActionOptions"
            @update:model-value="update('cardClickAction', $event)"
          />
        </template>
      </Section>
    </SettingsGroup>

    <SettingsGroup data-section="translation" :title="t('sub.translation')" :description="t('settings.translationDescription')">
      <Section
        :title="t('settings.languageTitle')"
        :description="t('settings.languageDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.translationLanguage"
            :options="LANGUAGE_OPTIONS"
            @update:model-value="update('translationLanguage', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.dictionaryTitle')"
        :description="t('settings.dictionaryDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.dictionarySource"
            :options="dictionarySourceOptions"
            @update:model-value="update('dictionarySource', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.examplesTitle')"
        :description="t('settings.examplesDescription')"
      >
        <template #bar>
          <Toggle
            :model-value="settings.showWordExamples"
            @update:model-value="update('showWordExamples', $event)"
          />
        </template>
      </Section>
    </SettingsGroup>

    <SettingsGroup data-section="program" :title="t('sub.program')" :description="t('settings.programDescription')">
      <Section
        :title="t('settings.themeTitle')"
        :description="t('settings.themeDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.theme"
            :options="themeOptions"
            @update:model-value="update('theme', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.uiLanguageTitle')"
        :description="t('settings.uiLanguageDescription')"
      >
        <template #bar>
          <Select
            :model-value="settings.uiLanguage"
            :options="uiLanguageOptions"
            @update:model-value="update('uiLanguage', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.windowScaleTitle')"
        :description="t('settings.windowScaleDescription')"
      >
        <template #bar>
          <StepSlider
            :model-value="settings.windowScale"
            :min="70"
            :max="150"
            :step="10"
            :unit="t('unit.percent')"
            :label="t('settings.windowScaleTitle')"
            @update:model-value="update('windowScale', $event)"
          />
        </template>
      </Section>

      <Section
        :title="t('settings.repetitionStripTitle')"
        :description="t('settings.repetitionStripDescription')"
      >
        <template #bar>
          <Toggle :model-value="settings.repetitionStrip" @update:model-value="update('repetitionStrip', $event)" />
        </template>
      </Section>

      <Section
        :title="t('settings.autostartTitle')"
        :description="autostartFailed ? t('settings.autostartError') : t('settings.autostartDescription')"
      >
        <template #bar>
          <Toggle :model-value="autostart" @update:model-value="setAutostart" />
        </template>
      </Section>

      <Section :title="t('settings.dataFolderTitle')" :description="t('settings.filesDescription')">
        <template #bar>
          <ActionButton @click="openDataFolder">
            {{ t("action.openFolder") }}
          </ActionButton>
        </template>
        <p class="data-path text-body-13">{{ dataFolder }}</p>
      </Section>

      <Section :title="t('settings.whatWhereTitle')" :description="t('settings.whatWhereDescription')">
        <div class="files">
          <div v-for="group of DATA_FILES" :key="group.titleKey" class="files__group">
            <p class="files__title text-body-13-strong">{{ t(group.titleKey) }}</p>
            <p class="files__note text-body-13">{{ t(group.noteKey) }}</p>
            <dl class="files__list">
              <template v-for="file of group.files" :key="file.name">
                <dt class="files__name text-mono-13">{{ file.name }}</dt>
                <dd class="files__text text-body-13">{{ t(file.textKey) }}</dd>
              </template>
            </dl>
          </div>
        </div>
      </Section>
    </SettingsGroup>

    <!-- Как в расширении: без подписи группы, заголовок стоит внутри карточки. -->
    <SettingsGroup>
      <Section :title="t('supportMe.title')" :description="t('supportMe.description')">
        <template #bar>
          <!-- Официальная кнопка Ko-fi лежит в самой программе: при открытии настроек запросов к Ko-fi нет. -->
          <button class="kofi" :title="t('supportMe.button')" @click="openUrl(KOFI_URL)">
            <img :src="kofiButton" :alt="t('supportMe.button')" class="kofi__img">
          </button>
        </template>
      </Section>
    </SettingsGroup>
  </div>
</template>

<style scoped>
/* Заголовок свёрнутого блока «Тонкая настройка»: отделён линией, как строки настроек. */
.fine-toggle {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  align-self: flex-start;
  margin-top: 24px;
  padding: 24px 0 0;
  width: 100%;
  border: none;
  border-top: 1px solid var(--overlay-weak);
  background: none;
  color: var(--text-secondary);
  text-align: left;
  cursor: pointer;
  transition: color 0.15s ease-in-out;
}
.fine-toggle:hover {
  color: var(--color);
}
/* Та же нарисованная в CSS «галочка», что у сворачиваемых групп. */
.fine-toggle__chevron {
  width: 6px;
  height: 6px;
  border: solid currentColor;
  border-width: 0 1.5px 1.5px 0;
  transform: translateY(-2px) rotate(45deg);
  transition: transform 0.15s ease-in-out;
}
.fine-toggle__chevron--open {
  transform: translateY(1px) rotate(-135deg);
}

.data-path {
  margin: 0;
  color: var(--text-tertiary);
  word-break: break-all;
}

.page {
  display: flex;
  flex-direction: column;
  gap: 32px;
}

.position-actions {
  display: flex;
  gap: 8px;
}

.kofi {
  display: inline-flex;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: none;
  transition: filter 0.15s ease-in-out;
}
.kofi:hover {
  filter: brightness(1.08);
}
/* Высота как у остальных кнопок настроек, ширина следует за картинкой (980x198). */
.kofi__img {
  display: block;
  height: 36px;
  width: auto;
}

.files {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.files__group {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.files__title,
.files__note {
  margin: 0;
}
.files__title {
  color: var(--color);
}
.files__note {
  color: var(--text-tertiary);
}

.files__list {
  display: grid;
  /* Ширина первой колонки одна на все группы, чтобы пояснения стояли ровно друг под другом. */
  grid-template-columns: 200px 1fr;
  gap: 6px 16px;
  margin: 8px 0 0;
}

.files__name {
  color: var(--color);
  user-select: text;
}

.files__text {
  margin: 0;
  color: var(--text-secondary);
}
</style>
