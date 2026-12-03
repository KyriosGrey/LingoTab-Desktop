<script setup lang="ts">
// Серая плашка-подсказка над содержимым страницы (компонент "Info Tip" в Figma):
// значок «i», текст и, если нужно, кнопка справа (слот "action").
import Icon from "./Icon.vue";
</script>

<template>
  <div class="info-tip">
    <Icon name="updates" class="info-tip__icon" />
    <p class="info-tip__text text-body-13"><slot /></p>
    <slot name="action" />
  </div>
</template>

<style scoped>
.info-tip {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 10px 10px 14px;
  border-radius: 8px;
  background: var(--overlay-weak);
}

.info-tip__icon {
  flex-shrink: 0;
  width: 20px;
  height: 20px;
  color: var(--text-secondary);
}

.info-tip__text {
  flex: 1;
  margin: 0;
  color: var(--text-secondary);
}
</style>
