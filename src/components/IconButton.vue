<script setup lang="ts">
// Кнопка-значок 36×36 с подсказкой над ней (компоненты "Word/Action Button" и "Tooltip" в Figma).
// Подсказка — общий стиль data-tip из styles/index.css.
import type { IconName } from "../icons";
import Icon from "./Icon.vue";

defineProps<{
  icon: IconName
  // Текст подсказки; он же — название кнопки для экранного диктора.
  label: string
  disabled?: boolean
}>();
</script>

<template>
  <button class="icon-btn" :disabled="disabled" :aria-label="label" :data-tip="label">
    <Icon :name="icon" class="icon-btn__icon" />
  </button>
</template>

<style scoped>
.icon-btn {
  display: inline-flex;
  flex-shrink: 0;
  padding: 6px;
  border: none;
  border-radius: 4px;
  background: var(--overlay-weak);
  color: var(--color);
  transition: background-color 0.13s ease-in-out;
}
.icon-btn:hover:not(:disabled) {
  background: var(--overlay-strong);
}
.icon-btn:disabled {
  opacity: 0.4;
  cursor: default;
}

.icon-btn__icon {
  width: 24px;
  height: 24px;
}
</style>
