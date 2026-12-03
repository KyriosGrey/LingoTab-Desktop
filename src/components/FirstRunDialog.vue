<script setup lang="ts">
// Окно первого запуска (макет «Screen · Первый запуск · шаг 1/2», 30.11.2026).
// Показывается один раз — у новой установки, пока не нажата «Понятно» или «В настройки».
// Шаг 1: приветствие и четыре главные настройки. Шаг 2: короткий гид «Как это работает».
// Крестика нет, клик по затемнению окно не закрывает; Esc на любом шаге работает как «Понятно».
// «Понятно» через секунду показывает первую карточку (ядро, команда show_first_card),
// «В настройки» открывает страницу настроек без карточки.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import ActionButton from "./ActionButton.vue";
import Icon from "./Icon.vue";
import Modal from "./Modal.vue";
import NumberField from "./NumberField.vue";
import PrimaryButton from "./PrimaryButton.vue";
import Section from "./Section.vue";
import Select from "./Select.vue";
import Toggle from "./Toggle.vue";
import mascotAvatar from "../assets/mascot-avatar.jpg";
import LANGUAGES from "../data/googleTranslateLanguages";
import { t, UI_LANGUAGES } from "../i18n";
import type { Settings } from "../settings";

const props = defineProps<{
  settings: Settings
}>();

const emit = defineEmits<{
  update: [key: keyof Settings, value: unknown]
  // "ok" — «Понятно» или Esc, "settings" — «В настройки».
  done: [how: "ok" | "settings"]
}>();

const step = ref<1 | 2>(1);

const LANGUAGE_OPTIONS = LANGUAGES.map(({ code, lang }) => ({ value: code, text: lang }));
const uiLanguageOptions = computed(() => [
  { value: "auto", text: t("settings.uiLanguageAuto") },
  ...UI_LANGUAGES.map(({ code, name }) => ({ value: code, text: name })),
]);

// Автозапуск хранится не в настройках, а в реестре Windows — как в «Настройках».
const autostart = ref(false);
async function setAutostart(enabled: boolean) {
  try {
    await invoke("set_autostart", { enabled });
  }
  catch {
    // Ошибку покажет строка в «Настройках»; здесь просто остаётся прежнее состояние.
  }
  autostart.value = await invoke<boolean>("get_autostart");
}

let finished = false;
function finish(how: "ok" | "settings") {
  if (finished) return;
  finished = true;
  emit("done", how);
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") finish("ok");
}
onMounted(async () => {
  window.addEventListener("keydown", onKeydown);
  autostart.value = await invoke<boolean>("get_autostart");
});
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));

const steps = computed(() => [
  { title: t("firstRun.step1Title"), text: t("firstRun.step1Text") },
  { title: t("firstRun.step2Title"), text: t("firstRun.step2Text") },
  { title: t("firstRun.step3Title"), text: t("firstRun.step3Text") },
]);
</script>

<template>
  <Modal
    :model-value="true"
    :show-close="false"
    :close-on-overlay="false"
    max-width="520px"
    @update:model-value="finish('ok')"
  >
    <!-- ===== Шаг 1: приветствие и главные настройки ===== -->
    <div v-if="step === 1" class="first-run__body">
      <div class="first-run__hello">
        <img class="first-run__mascot" :src="mascotAvatar" alt="" draggable="false">
        <div class="first-run__hello-text">
          <h2 class="first-run__title text-heading-24">{{ t("firstRun.title") }}</h2>
          <p class="first-run__lead text-body-13">{{ t("firstRun.text") }}</p>
        </div>
      </div>

      <div class="first-run__settings">
        <Section :title="t('settings.languageTitle')" :description="t('firstRun.languageDescription')">
          <template #bar>
            <Select
              :model-value="props.settings.translationLanguage"
              :options="LANGUAGE_OPTIONS"
              @update:model-value="emit('update', 'translationLanguage', $event)"
            />
          </template>
        </Section>
        <Section :title="t('settings.uiLanguageTitle')" :description="t('settings.uiLanguageDescription')">
          <template #bar>
            <Select
              :model-value="props.settings.uiLanguage"
              :options="uiLanguageOptions"
              @update:model-value="emit('update', 'uiLanguage', $event)"
            />
          </template>
        </Section>
        <Section :title="t('settings.intervalTitle')" :description="t('settings.intervalDescription')">
          <template #bar>
            <NumberField
              :model-value="props.settings.cardIntervalMinutes"
              :min="1"
              :max="1440"
              :unit="t('unit.minutes')"
              @update:model-value="emit('update', 'cardIntervalMinutes', $event)"
            />
          </template>
        </Section>
        <Section :title="t('settings.autostartTitle')" :description="t('firstRun.autostartDescription')">
          <template #bar>
            <Toggle :model-value="autostart" @update:model-value="setAutostart" />
          </template>
        </Section>
      </div>

      <div class="first-run__footer">
        <span class="first-run__dots"><i class="first-run__dot first-run__dot--on" /><i class="first-run__dot" /></span>
        <PrimaryButton @click="step = 2">{{ t("firstRun.next") }}</PrimaryButton>
      </div>
    </div>

    <!-- ===== Шаг 2: как это работает ===== -->
    <div v-else class="first-run__body">
      <h2 class="first-run__title text-heading-24">{{ t("firstRun.howTitle") }}</h2>

      <ol class="first-run__steps">
        <li v-for="(item, index) of steps" :key="index" class="first-run__step">
          <span class="first-run__number text-body-13-strong">{{ index + 1 }}</span>
          <span class="first-run__step-text">
            <span class="first-run__step-title text-body-13-strong">{{ item.title }}</span>
            <span class="first-run__step-desc text-body-13">{{ item.text }}</span>
          </span>
        </li>
      </ol>

      <div class="first-run__more">
        <span class="first-run__more-label text-caption-12">{{ t("firstRun.moreLabel") }}</span>
        <p class="first-run__lead text-body-13">{{ t("firstRun.moreText") }}</p>
      </div>

      <div class="first-run__note text-body-13">
        <Icon name="eye" class="first-run__note-icon" />
        {{ t("firstRun.cardNote") }}
      </div>

      <div class="first-run__footer">
        <span class="first-run__dots"><i class="first-run__dot" /><i class="first-run__dot first-run__dot--on" /></span>
        <div class="first-run__buttons">
          <ActionButton @click="finish('settings')">{{ t("firstRun.toSettings") }}</ActionButton>
          <PrimaryButton @click="finish('ok')">{{ t("firstRun.gotIt") }}</PrimaryButton>
        </div>
      </div>
    </div>
  </Modal>
</template>

<style scoped>
.first-run__body {
  display: flex;
  flex-direction: column;
  gap: 24px;
  /* Modal даёт отступ 24 и пустую шапку; в макете окно просторнее. */
  margin: -8px 8px 4px;
}

.first-run__hello {
  display: flex;
  align-items: center;
  gap: 20px;
}
.first-run__mascot {
  flex-shrink: 0;
  width: 64px;
  height: 64px;
  border-radius: 16px;
}
.first-run__hello-text {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.first-run__title {
  margin: 0;
  color: var(--color);
}
.first-run__lead {
  margin: 0;
  color: var(--text-secondary);
}

/* Строки настроек плотнее, чем на странице «Настройки». */
.first-run__settings :deep(.section:not(:first-child)) {
  margin-top: 16px;
  padding-top: 16px;
}

.first-run__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.first-run__buttons {
  display: flex;
  gap: 12px;
}
.first-run__dots {
  display: flex;
  gap: 6px;
}
.first-run__dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--overlay-strong);
}
.first-run__dot--on {
  background: var(--accent-color);
}

.first-run__steps {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.first-run__step {
  display: flex;
  gap: 14px;
}
.first-run__number {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 28px;
  height: 28px;
  border-radius: 50%;
  border: 1px solid var(--accent-color-hover);
  background: var(--accent-color-tint);
  color: var(--color);
}
.first-run__step-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.first-run__step-title {
  color: var(--color);
}
.first-run__step-desc {
  color: var(--text-secondary);
}

.first-run__more {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-top: 16px;
  border-top: 1px solid var(--overlay-weak);
}
.first-run__more-label {
  color: var(--text-tertiary);
}

.first-run__note {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 8px;
  background: var(--accent-color-tint);
  color: var(--color);
}
.first-run__note-icon {
  flex-shrink: 0;
  width: 18px;
  height: 18px;
}
</style>
