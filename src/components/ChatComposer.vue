<script setup lang="ts">
// Поле ввода сообщения в «Чате» на странице «Диалоги» — стоит там же, где у «Разговора» кнопка
// микрофона, и в той же форме капсулы. Enter отправляет, Shift+Enter — новая строка.
// Пока собеседник отвечает, писать можно, отправить — нет. Разговор окончен — поле погашено,
// как кнопка микрофона у «Разговора».
import { nextTick, ref, watch } from "vue";
import { t } from "../i18n";
import Icon from "./Icon.vue";

const props = defineProps<{
  canSend: boolean
  disabled: boolean
}>();

const emit = defineEmits<{
  send: [text: string]
}>();

const text = ref("");
const fieldEl = ref<HTMLTextAreaElement>();

function submit() {
  if (!props.canSend || !text.value.trim()) return;
  emit("send", text.value);
  text.value = "";
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
    event.preventDefault();
    submit();
  }
}

// Собеседник ответил — курсор снова в поле, чтобы сразу писать.
watch(() => props.canSend, async (can) => {
  if (!can) return;
  await nextTick();
  fieldEl.value?.focus();
}, { immediate: true });
</script>

<template>
  <div class="composer" :class="{ 'composer--disabled': disabled }">
    <textarea
      ref="fieldEl"
      v-model="text"
      class="composer__field text-body-15"
      rows="1"
      :disabled="disabled"
      :placeholder="t('dialogs.inputPlaceholder')"
      @keydown="onKeydown"
      @keypress.enter.exact.prevent
    />
    <button
      class="composer__send"
      :disabled="!canSend || !text.trim()"
      :aria-label="t('dialogs.send')"
      :title="t('dialogs.send')"
      @click="submit"
    >
      <Icon name="send" class="composer__send-icon" />
    </button>
  </div>
</template>

<style scoped>
.composer {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  width: 100%;
  max-width: 640px;
  min-height: 48px;
  padding: 5px 5px 5px 18px;
  border: 1px solid var(--overlay-strong);
  border-radius: 24px;
  background: var(--overlay-weak);
  transition: border-color 0.15s ease-in-out;
}
.composer:focus-within {
  border-color: var(--accent-color-hover);
}
.composer--disabled {
  opacity: 0.4;
}

/* Поле растёт по тексту до пяти строк, дальше прокручивается. */
.composer__field {
  flex: 1;
  min-width: 0;
  max-height: 120px;
  field-sizing: content;
  margin: 0;
  padding: 7px 0;
  resize: none;
  border: none;
  background: none;
  color: var(--color);
  font-family: inherit;
  user-select: text;
  outline: none;
}
.composer__field::placeholder {
  color: var(--text-tertiary);
}

.composer__send {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 36px;
  height: 36px;
  border: 1px solid var(--primary-btn-border);
  border-radius: 50%;
  background: var(--primary-btn-bg);
  color: var(--on-accent-color);
  transition: filter 0.15s ease-in-out, opacity 0.15s ease-in-out;
}
.composer__send:hover:not(:disabled) {
  filter: brightness(1.1);
}
.composer__send:disabled {
  opacity: 0.4;
  cursor: default;
}

.composer__send-icon {
  width: 18px;
  height: 18px;
}
</style>
