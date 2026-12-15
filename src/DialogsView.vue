<script setup lang="ts">
// Страница «Диалоги»: голосовые разговоры с ИИ-собеседником через Gemini Live по ключу
// пользователя. Две вкладки, как у «Предложений»: «Разговор» и «Настройки» (блоки промта).
// На «Разговоре»: экран «нет ключа», «готовы поговорить?» и сам разговор (components/DialogChat.vue,
// ведёт его dialogs/session.ts).
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import ActionButton from "./components/ActionButton.vue";
import DialogChat from "./components/DialogChat.vue";
import EmptyState from "./components/EmptyState.vue";
import GeminiKeyForm from "./components/GeminiKeyForm.vue";
import Icon from "./components/Icon.vue";
import Modal from "./components/Modal.vue";
import NumberField from "./components/NumberField.vue";
import PrimaryButton from "./components/PrimaryButton.vue";
import PromptBlock from "./components/PromptBlock.vue";
import Select from "./components/Select.vue";
import SettingsGroup from "./components/SettingsGroup.vue";
import { blockDefault, blockText, pickTopic, type BlockKey } from "./dialogs/prompt";
import { createSession } from "./dialogs/session";
import { t, uiLanguage } from "./i18n";
import type { Settings } from "./settings";

export type DialogsTab = "talk" | "settings";

const KEY_HELP_URL = "https://aistudio.google.com/apikey";
const USAGE_URL = "https://aistudio.google.com/usage";
// Готовые голоса Gemini Live.
const VOICES = ["Kore", "Puck", "Charon", "Fenrir", "Aoede", "Leda", "Orus", "Zephyr"];

const props = defineProps<{
  settings: Settings
  tab: DialogsTab
}>();

const emit = defineEmits<{
  update: [key: keyof Settings, value: Settings[keyof Settings]]
  "update:tab": [tab: DialogsTab]
}>();

const activeTab = computed({
  get: () => props.tab,
  set: (tab: DialogsTab) => emit("update:tab", tab),
});

// ---------- блоки промта ----------
function text(key: BlockKey) {
  return blockText(props.settings, key);
}

function isChanged(key: BlockKey) {
  return key in props.settings.dialogPrompt && props.settings.dialogPrompt[key] !== blockDefault(key);
}

// Текст, совпадающий со стандартным, не хранится: тогда блок и дальше следует за языком интерфейса.
function setBlock(key: BlockKey, value: string) {
  const next = { ...props.settings.dialogPrompt };
  if (value === blockDefault(key)) delete next[key];
  else next[key] = value;
  emit("update", "dialogPrompt", next);
}

// Служебная часть меняется только после подтверждения.
const serviceOpen = ref(false);
const serviceEl = ref<HTMLTextAreaElement>();
const pendingService = ref<{ value: string, reset: boolean }>();

function onServiceChange(event: Event) {
  const value = (event.target as HTMLTextAreaElement).value;
  if (value !== text("service")) pendingService.value = { value, reset: false };
}

function cancelService() {
  if (serviceEl.value) serviceEl.value.value = text("service");
  pendingService.value = undefined;
}

function confirmService() {
  if (pendingService.value) setBlock("service", pendingService.value.value);
  pendingService.value = undefined;
}

// ---------- ключ ----------
const editingKey = ref(false);

function saveKey(key: string) {
  emit("update", "geminiKey", key);
  editingKey.value = false;
}

// ---------- экран «готовы поговорить?» ----------
// Тема выбирается заранее, чтобы показать её до начала разговора; меняется, если поменяли список.
const topic = ref(pickTopic(props.settings));
watch(() => text("topics"), () => (topic.value = pickTopic(props.settings)));

// ---------- разговор ----------
const session = createSession();
// Цель запоминается на время разговора: правка настроек посреди разговора его не меняет.
const conversationGoal = ref("");

// Пояснения исправителя — на языке интерфейса (название языка по-английски, для модели).
function explanationLanguage() {
  return new Intl.DisplayNames(["en"], { type: "language" }).of(uiLanguage.value) ?? "English";
}

function startConversation() {
  conversationGoal.value = text("goal").trim();
  emit("update", "dialogLastTopic", topic.value);
  session.start(props.settings, topic.value, explanationLanguage());
  // Следующий разговор («Начать заново») возьмёт другую тему.
  topic.value = pickTopic({ ...props.settings, dialogLastTopic: topic.value });
}

// Ушли со страницы — разговор закрывается, микрофон и звук освобождаются.
onBeforeUnmount(() => session.cleanup());

const readyText = computed(() => {
  const goal = text("goal").trim();
  const lines = topic.value ? [t("dialogs.readyTopic", { topic: topic.value })] : [];
  if (goal) lines.push(t("dialogs.readyGoal", { goal }));
  return lines.join("\n");
});
</script>

<template>
  <div class="dialogs">
    <!-- ========== Разговор ========== -->
    <template v-if="activeTab === 'talk'">
      <EmptyState
        v-if="!settings.geminiKey"
        icon="key"
        :title="t('dialogs.noKeyTitle')"
        :text="t('dialogs.noKeyText')"
      >
        <div class="dialogs__connect">
          <GeminiKeyForm @save="saveKey" />
          <button class="dialogs__link text-body-13-strong" @click="openUrl(KEY_HELP_URL)">
            {{ t("dialogs.keyHowTo") }}
          </button>
          <p class="dialogs__privacy text-caption-12">{{ t("dialogs.keyPrivacy") }}</p>
        </div>
      </EmptyState>

      <DialogChat
        v-else-if="session.state.phase !== 'idle'"
        :session="session"
        :goal="conversationGoal"
        @restart="startConversation"
      />

      <EmptyState
        v-else
        icon="dialogs"
        :title="t('dialogs.readyTitle')"
        :text="readyText"
      >
        <div class="dialogs__start">
          <PrimaryButton @click="startConversation">
            <Icon name="dialogs" class="dialogs__button-icon" />
            {{ t("dialogs.start") }}
          </PrimaryButton>
          <p class="dialogs__note text-caption-12">{{ t("dialogs.startNote", { count: settings.dialogMaxTurns }) }}</p>
        </div>
      </EmptyState>
    </template>

    <!-- ========== Настройки ========== -->
    <div v-else class="dialogs__settings">
      <SettingsGroup :title="t('dialogs.talkGroup')" :description="t('dialogs.talkGroupDescription')">
        <PromptBlock
          :label="t('dialogs.topicsLabel')"
          :model-value="text('topics')"
          :can-reset="isChanged('topics')"
          @change="setBlock('topics', $event)"
          @reset="setBlock('topics', blockDefault('topics'))"
        />
        <PromptBlock
          :label="t('dialogs.goalLabel')"
          :model-value="text('goal')"
          :placeholder="t('dialogs.goalPlaceholder')"
          :can-reset="isChanged('goal')"
          @change="setBlock('goal', $event)"
          @reset="setBlock('goal', blockDefault('goal'))"
        />
      </SettingsGroup>

      <SettingsGroup :title="t('dialogs.partnerGroup')" :description="t('dialogs.partnerGroupDescription')">
        <PromptBlock
          :label="t('dialogs.partnerLabel')"
          :model-value="text('partner')"
          :can-reset="isChanged('partner')"
          @change="setBlock('partner', $event)"
          @reset="setBlock('partner', blockDefault('partner'))"
        />
        <PromptBlock
          :label="t('dialogs.levelLabel')"
          :model-value="text('level')"
          :can-reset="isChanged('level')"
          @change="setBlock('level', $event)"
          @reset="setBlock('level', blockDefault('level'))"
        />
        <!-- Компактные строки, как в макете: подпись того же размера, что у блоков промта. -->
        <div class="dialogs__row">
          <div class="dialogs__row-text">
            <span class="text-body-13-strong">{{ t("dialogs.voiceTitle") }}</span>
            <span class="dialogs__row-description text-caption-12">{{ t("dialogs.voiceDescription") }}</span>
          </div>
          <div class="dialogs__voice">
            <Select
              :model-value="settings.dialogVoice"
              :options="VOICES.map((voice) => ({ value: voice, text: voice }))"
              @update:model-value="emit('update', 'dialogVoice', $event)"
            />
          </div>
        </div>
        <div class="dialogs__row">
          <div class="dialogs__row-text">
            <span class="text-body-13-strong">{{ t("dialogs.turnsTitle") }}</span>
            <span class="dialogs__row-description text-caption-12">{{ t("dialogs.turnsDescription") }}</span>
          </div>
          <NumberField
            :model-value="settings.dialogMaxTurns"
            :min="1"
            :max="30"
            :unit="t('unit.replies')"
            @update:model-value="emit('update', 'dialogMaxTurns', $event)"
          />
        </div>
      </SettingsGroup>

      <SettingsGroup :title="t('dialogs.grammarGroup')" :description="t('dialogs.grammarGroupDescription')">
        <PromptBlock
          :label="t('dialogs.grammarLabel')"
          :model-value="text('grammar')"
          :can-reset="isChanged('grammar')"
          @change="setBlock('grammar', $event)"
          @reset="setBlock('grammar', blockDefault('grammar'))"
        />
        <PromptBlock
          :label="t('dialogs.wordsLabel')"
          :model-value="text('words')"
          :placeholder="t('dialogs.wordsPlaceholder')"
          :can-reset="isChanged('words')"
          @change="setBlock('words', $event)"
          @reset="setBlock('words', blockDefault('words'))"
        />

        <!-- Служебная часть видна, но свёрнута; правка — только после подтверждения. -->
        <div class="dialogs__service">
          <button class="dialogs__service-toggle text-body-13" :aria-expanded="serviceOpen" @click="serviceOpen = !serviceOpen">
            {{ t("dialogs.serviceLabel") }}
            <span class="dialogs__chevron" :class="{ 'dialogs__chevron--open': serviceOpen }" />
          </button>
          <template v-if="serviceOpen">
            <div class="dialogs__service-head">
              <p class="dialogs__service-text text-caption-12">{{ t("dialogs.serviceDescription") }}</p>
              <button
                v-if="isChanged('service')"
                class="dialogs__reset text-caption-12"
                @click="pendingService = { value: blockDefault('service'), reset: true }"
              >
                {{ t("dialogs.reset") }}
              </button>
            </div>
            <textarea
              ref="serviceEl"
              class="dialogs__service-field text-mono-13"
              :value="text('service')"
              spellcheck="false"
              @change="onServiceChange"
            />
          </template>
        </div>
      </SettingsGroup>

      <!-- Ключ Gemini -->
      <div class="dialogs__key">
        <template v-if="settings.geminiKey && !editingKey">
          <Icon name="key" class="dialogs__key-icon" />
          <span class="dialogs__key-status text-body-13">{{ t("dialogs.keyConnected") }}</span>
          <button class="dialogs__link text-body-13-strong" @click="openUrl(USAGE_URL)">{{ t("dialogs.usageLink") }}</button>
          <ActionButton @click="editingKey = true">{{ t("dialogs.changeKey") }}</ActionButton>
        </template>
        <GeminiKeyForm
          v-else
          class="dialogs__key-form"
          :initial="settings.geminiKey"
          :cancelable="!!settings.geminiKey"
          @save="saveKey"
          @cancel="editingKey = false"
        />
      </div>
    </div>

    <Modal
      :model-value="!!pendingService"
      :title="pendingService?.reset ? t('dialogs.serviceConfirmReset') : t('dialogs.serviceConfirmEdit')"
      max-width="420px"
      @update:model-value="cancelService"
    >
      <div class="dialogs__modal-footer">
        <ActionButton @click="cancelService">{{ t("dialogs.keyCancel") }}</ActionButton>
        <PrimaryButton @click="confirmService">
          {{ pendingService?.reset ? t("dialogs.confirmRestore") : t("dialogs.confirmChange") }}
        </PrimaryButton>
      </div>
    </Modal>
  </div>
</template>

<style scoped>
/* Страница занимает всю высоту окна, чтобы экраны «Разговора» стояли по центру. */
.dialogs {
  display: flex;
  flex-direction: column;
  flex: 1;
}

.dialogs :deep(.empty-state__text) {
  max-width: 360px;
  white-space: pre-line;
}

.dialogs__connect {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  width: 360px;
}
.dialogs__connect .key-form {
  width: 100%;
}

.dialogs__privacy {
  max-width: 340px;
  margin: 8px 0 0;
  color: var(--text-tertiary);
}

.dialogs__start {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
}

.dialogs__button-icon {
  width: 16px;
  height: 16px;
}

.dialogs__note {
  margin: 0;
  color: var(--text-tertiary);
}

.dialogs__link {
  padding: 0;
  border: none;
  background: none;
  color: var(--accent-color);
}
.dialogs__link:hover {
  color: var(--accent-color-hover);
}

.dialogs__settings {
  display: flex;
  flex-direction: column;
  gap: 40px;
}

.dialogs__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  margin-top: 20px;
}

.dialogs__row-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.dialogs__row-description {
  color: var(--text-tertiary);
}

.dialogs__voice {
  flex-shrink: 0;
  width: 200px;
}
.dialogs__voice :deep(.select-field) {
  width: 100%;
}

.dialogs__service {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 20px;
  padding-top: 16px;
  border-top: 1px solid var(--overlay-weak);
}

.dialogs__service-toggle {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  align-self: flex-start;
  padding: 0;
  border: none;
  background: none;
  color: var(--text-secondary);
}
.dialogs__service-toggle:hover {
  color: var(--color);
}

.dialogs__chevron {
  width: 6px;
  height: 6px;
  margin-top: -3px;
  border: solid currentColor;
  border-width: 0 1.5px 1.5px 0;
  transform: rotate(45deg);
  transition: transform 0.15s ease-in-out;
}
.dialogs__chevron--open {
  margin-top: 3px;
  transform: rotate(-135deg);
}

.dialogs__service-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.dialogs__service-text {
  margin: 0;
  color: var(--text-tertiary);
}

.dialogs__reset {
  flex-shrink: 0;
  padding: 0;
  border: none;
  background: none;
  color: var(--text-tertiary);
}
.dialogs__reset:hover {
  color: var(--color);
}

.dialogs__service-field {
  width: 100%;
  field-sizing: content;
  padding: 10px 12px;
  resize: none;
  border-radius: 8px;
  border: 1px solid var(--overlay-weak);
  background: var(--surface-color);
  color: var(--text-secondary);
  user-select: text;
  outline: none;
}
.dialogs__service-field:focus {
  border-color: var(--accent-color-hover);
  color: var(--color);
}

.dialogs__key {
  display: flex;
  align-items: center;
  gap: 16px;
  min-height: 34px;
}

.dialogs__key-icon {
  width: 20px;
  height: 20px;
  color: var(--text-tertiary);
}

.dialogs__key-status {
  flex: 1;
  color: var(--text-secondary);
}

.dialogs__key-form {
  flex: 1;
}

.dialogs__modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
