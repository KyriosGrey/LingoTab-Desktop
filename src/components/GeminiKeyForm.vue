<script setup lang="ts">
// Поле для ключа Gemini API и кнопка «Сохранить». Стоит на экране «нет ключа» и в строке ключа
// внизу настроек диалога (там ещё с кнопкой «Отмена»). Ключ не проверяется заранее: если он
// неверный, это станет видно при попытке начать разговор.
import { ref } from "vue";
import { t } from "../i18n";
import ActionButton from "./ActionButton.vue";
import PrimaryButton from "./PrimaryButton.vue";

const props = defineProps<{
  initial?: string
  cancelable?: boolean
}>();

const emit = defineEmits<{
  save: [key: string]
  cancel: []
}>();

const key = ref(props.initial ?? "");

function save() {
  if (key.value.trim()) emit("save", key.value.trim());
}
</script>

<template>
  <form class="key-form" @submit.prevent="save">
    <input
      v-model="key"
      class="key-form__input text-body-13"
      :placeholder="t('dialogs.keyPlaceholder')"
      spellcheck="false"
      autocomplete="off"
    >
    <ActionButton v-if="cancelable" type="button" @click="emit('cancel')">{{ t("dialogs.keyCancel") }}</ActionButton>
    <PrimaryButton :disabled="!key.trim()">{{ t("dialogs.keySave") }}</PrimaryButton>
  </form>
</template>

<style scoped>
.key-form {
  display: flex;
  align-items: center;
  gap: 8px;
}

.key-form__input {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border-radius: 6px;
  border: 1px solid var(--overlay-weak);
  background: var(--surface-color);
  color: var(--color);
  font-family: inherit;
  user-select: text;
  outline: none;
  transition: border-color 0.15s ease-in-out;
}
.key-form__input::placeholder {
  color: var(--text-tertiary);
}
.key-form__input:focus {
  border-color: var(--accent-color-hover);
}
</style>
