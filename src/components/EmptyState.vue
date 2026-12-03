<script setup lang="ts">
// Пустой список (компонент "Empty State" в Figma): значок, заголовок, пояснение и кнопка.
// Стоит по центру оставшегося места страницы; заголовок и кнопка — по желанию.
import type { IconName } from "../icons";
import Icon from "./Icon.vue";

defineProps<{
  icon: IconName
  title?: string
  text: string
}>();
</script>

<template>
  <div class="empty-state">
    <Icon :name="icon" class="empty-state__icon" />
    <p v-if="title" class="empty-state__title text-heading-18">{{ title }}</p>
    <p class="empty-state__text text-body-13">{{ text }}</p>
    <div v-if="$slots.default" class="empty-state__action">
      <slot />
    </div>
  </div>
</template>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  flex: 1;
  padding: 48px 0 80px;
  text-align: center;
}

.empty-state__icon {
  width: 32px;
  height: 32px;
  color: var(--text-secondary);
}

.empty-state__title,
.empty-state__text {
  margin: 0;
}

.empty-state__text {
  max-width: 300px;
  color: var(--text-secondary);
}

.empty-state__action {
  padding-top: 10px;
}
</style>
