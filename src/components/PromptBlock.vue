<script setup lang="ts">
// Блок промта на странице «Диалоги» → «Настройки» (компонент "Prompt Block" в Figma):
// подпись, ссылка «Вернуть по умолчанию» и поле, которое растёт вместе с текстом.
// Значение уходит наружу, когда поле теряет фокус, а не на каждую букву: каждое изменение
// настроек записывается в файл.
import { t } from "../i18n";

defineProps<{
  label: string
  modelValue: string
  placeholder?: string
  // Ссылка «Вернуть по умолчанию» видна, только когда текст отличается от стандартного.
  canReset?: boolean
}>();

defineEmits<{
  change: [value: string]
  reset: []
}>();
</script>

<template>
  <label class="prompt-block">
    <span class="prompt-block__head">
      <span class="text-body-13-strong">{{ label }}</span>
      <button
        v-if="canReset"
        type="button"
        class="prompt-block__reset text-caption-12"
        @click.prevent="$emit('reset')"
      >
        {{ t("dialogs.reset") }}
      </button>
    </span>
    <textarea
      class="prompt-block__field text-body-13"
      :value="modelValue"
      :placeholder="placeholder"
      spellcheck="false"
      @change="$emit('change', ($event.target as HTMLTextAreaElement).value)"
    />
  </label>
</template>

<style scoped>
.prompt-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
}

/* Блоки идут подряд в карточке группы настроек, у которой нет своих отступов между строками. */
.prompt-block + .prompt-block {
  margin-top: 20px;
}

.prompt-block__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 18px;
}

.prompt-block__reset {
  padding: 0;
  border: none;
  background: none;
  color: var(--text-tertiary);
  transition: color 0.13s ease-in-out;
}
.prompt-block__reset:hover {
  color: var(--color);
}

/* field-sizing: поле само подстраивает высоту под строки текста. */
.prompt-block__field {
  width: 100%;
  min-height: 56px;
  field-sizing: content;
  padding: 10px 12px;
  resize: none;
  border-radius: 8px;
  border: 1px solid var(--overlay-weak);
  background: var(--surface-color);
  color: var(--color);
  font-family: inherit;
  user-select: text;
  outline: none;
  transition: border-color 0.15s ease-in-out;
}
.prompt-block__field::placeholder {
  color: var(--text-tertiary);
}
.prompt-block__field:focus {
  border-color: var(--accent-color-hover);
}
</style>
