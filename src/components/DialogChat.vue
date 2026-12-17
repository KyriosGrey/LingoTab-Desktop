<script setup lang="ts">
// Экран идущего разговора на странице «Диалоги» (макеты «разговор», «запись», «разговор окончен»,
// «разговор · лимит» в Figma): строка состояния с кнопкой «Завершить», цель и счётчик реплик,
// реплики собеседника с аватаром маскота, реплики пользователя с исправлениями, кнопка микрофона.
// Один экран на два вида разговора: голосом (dialogs/session.ts, внизу кнопка микрофона) и
// чатом (dialogs/chatSession.ts, внизу поле ввода). Сам разговор ведут они, здесь только показ.
import { computed, nextTick, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import mascotAvatar from "../assets/mascot-avatar.jpg";
import type { createChatSession } from "../dialogs/chatSession";
import type { createSession } from "../dialogs/session";
import { t, type MessageKey } from "../i18n";
import ActionButton from "./ActionButton.vue";
import ChatComposer from "./ChatComposer.vue";
import Icon from "./Icon.vue";
import PrimaryButton from "./PrimaryButton.vue";

const USAGE_URL = "https://aistudio.google.com/usage";

const props = defineProps<{
  session: ReturnType<typeof createSession> | ReturnType<typeof createChatSession>
  goal: string
}>();

defineEmits<{
  restart: []
}>();

const state = props.session.state;
const chat = computed(() => ("send" in props.session ? props.session : null));
const bottomEl = ref<HTMLElement>();

// Новая реплика или дописанный текст — докрутить страницу до конца.
watch(
  () => {
    const last = state.messages[state.messages.length - 1];
    return [state.messages.length, last?.text, last?.check?.state, state.phase];
  },
  async () => {
    await nextTick();
    bottomEl.value?.scrollIntoView({ block: "end" });
  },
);

// Ключи фраз собираются из состояния разговора (dialogs.status.*, dialogs.error.*).
function phrase(key: string) {
  return t(key as MessageKey);
}

function toggleMic() {
  if ("send" in props.session) return;
  if (state.recording) props.session.stopTalking();
  else props.session.startTalking();
}
</script>

<template>
  <div class="chat">
    <div class="chat__top">
      <div class="chat__header">
        <p class="chat__status text-body-13">{{ phrase(`dialogs.status.${state.status}`) }}</p>
        <ActionButton
          v-if="state.phase === 'connecting' || state.phase === 'active' || state.phase === 'ending'"
          @click="session.finish()"
        >
          {{ t("dialogs.finish") }}
        </ActionButton>
      </div>
      <div class="chat__goal">
        <span class="chat__goal-text text-body-13">{{ goal ? t("dialogs.readyGoal", { goal }) : t("dialogs.noGoal") }}</span>
        <span class="chat__turns text-caption-12">{{ t("dialogs.turns", { count: state.turns, max: state.maxTurns }) }}</span>
      </div>
    </div>

    <div class="chat__messages">
      <template v-for="message of state.messages" :key="message.id">
        <div v-if="message.role === 'ai'" class="chat__ai">
          <img class="chat__avatar" :src="mascotAvatar" alt="" draggable="false">
          <p class="chat__bubble chat__bubble--ai text-body-15" :class="{ 'chat__bubble--pending': message.pending }">
            {{ message.pending ? "…" : message.text }}
          </p>
        </div>

        <div v-else class="chat__user">
          <p class="chat__bubble chat__bubble--user text-body-15" :class="{ 'chat__bubble--pending': message.pending }">
            {{ message.pending ? t("dialogs.speakNow") : message.text }}
          </p>
          <p v-if="message.check?.state === 'checking'" class="chat__check chat__check--checking text-caption-12">{{ t("dialogs.checking") }}</p>
          <p v-else-if="message.check?.state === 'ok'" class="chat__check chat__check--ok text-caption-12">✓</p>
          <p v-else-if="message.check?.state === 'failed'" class="chat__check chat__check--failed text-caption-12">{{ t("dialogs.checkFailed") }}</p>
          <!-- Исправленный вариант: подсвечены только изменённые слова, пояснение — по наведению. -->
          <p
            v-else-if="message.check?.state === 'fixed'"
            class="chat__check text-caption-12"
            :data-tip="message.check.explanation || undefined"
            data-tip-pos="bottom"
            data-tip-align="end"
          >
            <template v-for="(part, index) of message.check.parts" :key="index">
              <span :class="{ 'chat__changed': part.changed }">{{ part.text }}</span>{{ " " }}
            </template>
          </p>
        </div>
      </template>

      <div v-if="state.phase === 'ended'" class="chat__plate-row">
        <div class="chat__ended">
          <p class="text-body-13-strong">{{ t("dialogs.ended") }}</p>
          <PrimaryButton @click="$emit('restart')">{{ t("dialogs.restart") }}</PrimaryButton>
        </div>
      </div>

      <div v-if="state.phase === 'error' && state.error" class="chat__plate-row">
        <div class="chat__error">
          <p class="chat__error-title text-body-13-strong">{{ phrase(`dialogs.error.${state.error}Title`) }}</p>
          <p class="chat__error-text text-body-13">{{ phrase(`dialogs.error.${state.error}Text`) }}</p>
          <div class="chat__error-actions">
            <button v-if="state.error === 'limit'" class="chat__error-link text-body-13-strong" @click="openUrl(USAGE_URL)">
              {{ t("dialogs.usageLink") }}
            </button>
            <button class="chat__error-restart text-body-13-strong" @click="$emit('restart')">{{ t("dialogs.restart") }}</button>
          </div>
        </div>
      </div>

      <div ref="bottomEl" class="chat__bottom" />
    </div>

    <div class="chat__mic-row">
      <ChatComposer v-if="chat" :can-send="state.canTalk" :disabled="state.phase !== 'active'" @send="chat.send($event)" />
      <button
        v-else
        class="chat__mic text-body-13-strong"
        :class="{ 'chat__mic--recording': state.recording }"
        :disabled="!state.canTalk"
        @click="toggleMic"
      >
        <Icon :name="state.recording ? 'stop' : 'dialogs'" class="chat__mic-icon" />
        {{ state.recording ? t("dialogs.micRecording") : t("dialogs.micIdle") }}
      </button>
    </div>
  </div>
</template>

<style scoped>
/* Разговор занимает всю высоту окна: строка с кнопкой микрофона стоит внизу. */
.chat {
  display: flex;
  flex-direction: column;
  flex: 1;
  margin-top: -10px;
}

/* Состояние и цель остаются видны, когда длинный разговор прокручен вниз. */
.chat__top {
  position: sticky;
  top: 0;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 10px 0 16px;
  background: var(--window-color);
}

.chat__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 34px;
}

.chat__status {
  margin: 0;
  color: var(--text-secondary);
}

.chat__goal {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 9px 14px;
  border: 1px solid var(--overlay-strong);
  border-radius: 8px;
}

.chat__goal-text {
  min-width: 0;
  color: var(--text-secondary);
}

.chat__turns {
  flex-shrink: 0;
  color: var(--text-tertiary);
}

.chat__messages {
  display: flex;
  flex-direction: column;
  gap: 14px;
  flex: 1;
  padding-top: 4px;
}

.chat__ai {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  max-width: 80%;
}

.chat__avatar {
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  border-radius: 4px;
  object-fit: cover;
}

.chat__bubble {
  margin: 0;
  padding: 10px 14px;
  color: var(--color);
  user-select: text;
  white-space: pre-wrap;
}

.chat__bubble--ai {
  min-height: 42px;
  border: 1px solid var(--overlay-strong);
  border-radius: 0 8px 8px 8px;
  background: var(--card-bg);
}

.chat__user {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
  align-self: flex-end;
  max-width: 80%;
}

.chat__bubble--user {
  border-radius: 8px 8px 4px 8px;
  background: var(--accent-color-tint);
}

.chat__bubble--pending {
  color: var(--text-tertiary);
  font-style: italic;
}

.chat__check {
  margin: 0;
  color: var(--text-tertiary);
  text-align: right;
  user-select: text;
}
.chat__check--checking {
  font-style: italic;
}
.chat__check--ok,
.chat__changed {
  color: var(--success-color);
}
.chat__check--failed {
  color: var(--error-color);
}

.chat__plate-row {
  display: flex;
  justify-content: center;
  padding-top: 8px;
}

/* Плашка «Разговор окончен» (компонент "Dialog Ended"). */
.chat__ended {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 16px 24px;
  border: 1px solid var(--overlay-strong);
  border-radius: 12px;
  background: var(--card-bg);
}
.chat__ended p {
  margin: 0;
}

/* Плашка ошибки (компонент "Dialog Error"): цвета баннера ошибки перевода. */
.chat__error {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 440px;
  max-width: 100%;
  padding: 14px 16px;
  border: 1px solid var(--error-border);
  border-radius: 12px;
  background: var(--banner-error-bg);
  color: var(--banner-error-text);
}
.chat__error p {
  margin: 0;
}
.chat__error-text {
  opacity: 0.85;
}

.chat__error-actions {
  display: flex;
  gap: 20px;
  padding-top: 4px;
}

.chat__error-link,
.chat__error-restart {
  padding: 0;
  border: none;
  background: none;
}
.chat__error-link {
  color: var(--accent-color);
}
.chat__error-restart {
  color: var(--banner-error-text);
}
.chat__error-link:hover,
.chat__error-restart:hover {
  text-decoration: underline;
}

/* Последняя реплика докручивается так, чтобы её не закрывала строка с кнопкой микрофона. */
.chat__bottom {
  scroll-margin-bottom: 100px;
}

/* Кнопка микрофона прижата к низу окна (компонент "Mic Button"): у страницы нижний отступ 48,
   а кнопке нужно 18 от края, поэтому отрицательный отступ, как у строки состояния «Предложений».
   Тень цвета окна закрывает полосу под кнопкой, по которой прокручиваются реплики. */
.chat__mic-row {
  position: sticky;
  bottom: 18px;
  display: flex;
  justify-content: center;
  margin-bottom: -30px;
  padding-top: 12px;
  background: var(--window-color);
  box-shadow: 0 18px 0 var(--window-color);
}

.chat__mic {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  width: 300px;
  height: 48px;
  border: 1px solid var(--overlay-strong);
  border-radius: 24px;
  background: var(--overlay-weak);
  color: var(--color);
  transition: filter 0.15s ease-in-out, background-color 0.15s ease-in-out;
}
.chat__mic:hover:not(:disabled) {
  background: var(--overlay-strong);
}
.chat__mic:disabled {
  opacity: 0.4;
  cursor: default;
}

.chat__mic--recording {
  border-color: transparent;
  background: var(--error-color);
  color: var(--on-accent-color);
}
.chat__mic--recording:hover:not(:disabled) {
  background: var(--error-color);
  filter: brightness(1.1);
}

.chat__mic-icon {
  width: 20px;
  height: 20px;
}
</style>
