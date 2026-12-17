<script setup lang="ts">
// Страница «Диалоги»: разговоры с ИИ-собеседником по ключу Gemini пользователя. Три вкладки
// (подпункты меню, как у «Предложений»): «Разговор» — голосом через Gemini Live, «Чат» — перепиской
// с текстовой моделью, «Настройки» — общие блоки промта и служебная часть у каждого вида своя.
// На «Разговоре» и «Чате»: экран «нет ключа», «готовы поговорить?» и сам разговор
// (components/DialogChat.vue; ведут его dialogs/session.ts и dialogs/chatSession.ts).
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
import { createChatSession } from "./dialogs/chatSession";
import { blockDefault, blockText, pickTopic, type BlockKey, type ServiceKey } from "./dialogs/prompt";
import { createSession } from "./dialogs/session";
import { t, uiLanguage } from "./i18n";
import type { Settings } from "./settings";

export type DialogsTab = "talk" | "chat" | "settings";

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

// Служебные части (у разговора и у чата своя) меняются только после подтверждения.
const SERVICE_BLOCKS: { key: ServiceKey, label: "dialogs.serviceLabel" | "dialogs.chatServiceLabel" }[] = [
  { key: "service", label: "dialogs.serviceLabel" },
  { key: "chatService", label: "dialogs.chatServiceLabel" },
];
const serviceOpen = ref<Record<ServiceKey, boolean>>({ service: false, chatService: false });
const pendingService = ref<{ key: ServiceKey, value: string, reset: boolean, field?: HTMLTextAreaElement }>();

function onServiceChange(key: ServiceKey, event: Event) {
  const field = event.target as HTMLTextAreaElement;
  if (field.value !== text(key)) pendingService.value = { key, value: field.value, reset: false, field };
}

function cancelService() {
  const pending = pendingService.value;
  if (pending?.field) pending.field.value = text(pending.key);
  pendingService.value = undefined;
}

function confirmService() {
  if (pendingService.value) setBlock(pendingService.value.key, pendingService.value.value);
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

// ---------- разговор и чат ----------
const session = createSession();
const chatSession = createChatSession();
// Цель запоминается на время разговора: правка настроек посреди разговора его не меняет.
const conversationGoal = ref("");

// Пояснения исправителя — на языке интерфейса (название языка по-английски, для модели).
function explanationLanguage() {
  return new Intl.DisplayNames(["en"], { type: "language" }).of(uiLanguage.value) ?? "English";
}

function startConversation(kind: "talk" | "chat") {
  conversationGoal.value = text("goal").trim();
  emit("update", "dialogLastTopic", topic.value);
  if (kind === "chat") chatSession.start(props.settings, topic.value, explanationLanguage());
  else session.start(props.settings, topic.value, explanationLanguage());
  // Следующий разговор («Начать заново») возьмёт другую тему.
  topic.value = pickTopic({ ...props.settings, dialogLastTopic: topic.value });
}

// Ушли со страницы — разговор закрывается, микрофон и звук освобождаются.
onBeforeUnmount(() => {
  session.cleanup();
  chatSession.cleanup();
});

const activeSession = computed(() => (activeTab.value === "chat" ? chatSession : session));

const readyText = computed(() => {
  const goal = text("goal").trim();
  const lines = topic.value ? [t("dialogs.readyTopic", { topic: topic.value })] : [];
  if (goal) lines.push(t("dialogs.readyGoal", { goal }));
  return lines.join("\n");
});
</script>

<template>
  <div class="dialogs">
    <!-- ========== Разговор и Чат ========== -->
    <template v-if="activeTab === 'talk' || activeTab === 'chat'">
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
        v-else-if="activeSession.state.phase !== 'idle'"
        :key="activeTab"
        :session="activeSession"
        :goal="conversationGoal"
        @restart="startConversation(activeTab === 'chat' ? 'chat' : 'talk')"
      />

      <EmptyState
        v-else-if="activeTab === 'chat'"
        icon="chat"
        :title="t('dialogs.readyTitle')"
        :text="readyText"
      >
        <div class="dialogs__start">
          <PrimaryButton @click="startConversation('chat')">
            <Icon name="chat" class="dialogs__button-icon" />
            {{ t("dialogs.startChat") }}
          </PrimaryButton>
          <p class="dialogs__note text-caption-12">{{ t("dialogs.startChatNote", { count: settings.dialogMaxTurns }) }}</p>
        </div>
      </EmptyState>

      <EmptyState
        v-else
        icon="dialogs"
        :title="t('dialogs.readyTitle')"
        :text="readyText"
      >
        <div class="dialogs__start">
          <PrimaryButton @click="startConversation('talk')">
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

        <!-- Служебные части видны, но свёрнуты; правка — только после подтверждения. -->
        <div v-for="block of SERVICE_BLOCKS" :key="block.key" class="dialogs__service">
          <button
            class="dialogs__service-toggle text-body-13"
            :aria-expanded="serviceOpen[block.key]"
            @click="serviceOpen[block.key] = !serviceOpen[block.key]"
          >
            {{ t(block.label) }}
            <span class="dialogs__chevron" :class="{ 'dialogs__chevron--open': serviceOpen[block.key] }" />
          </button>
          <template v-if="serviceOpen[block.key]">
            <div class="dialogs__service-head">
              <p class="dialogs__service-text text-caption-12">{{ t("dialogs.serviceDescription") }}</p>
              <button
                v-if="isChanged(block.key)"
                class="dialogs__reset text-caption-12"
                @click="pendingService = { key: block.key, value: blockDefault(block.key), reset: true }"
              >
                {{ t("dialogs.reset") }}
              </button>
            </div>
            <textarea
              class="dialogs__service-field text-mono-13"
              :value="text(block.key)"
              spellcheck="false"
              @change="onServiceChange(block.key, $event)"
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
