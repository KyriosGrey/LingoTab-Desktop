<script setup lang="ts">
import { ref } from 'vue'

const props = defineProps<{
  // Необязательна: группа из одной строки может обойтись заголовком самой строки.
  title?: string
  description?: string
  // Сворачиваемая группа: по клику на заголовок карточка с настройками прячется.
  collapsible?: boolean
}>()

const isOpen = ref(!props.collapsible)
</script>

<template>
  <div class="settings-group">
    <component
      :is="collapsible ? 'button' : 'div'"
      v-if="title || description"
      class="settings-group__header"
      :class="{ 'settings-group__header--button': collapsible }"
      :aria-expanded="collapsible ? isOpen : undefined"
      @click="collapsible && (isOpen = !isOpen)"
    >
      <span class="settings-group__heading">
        <span class="settings-group__title text-heading-18">{{ title }}</span>
        <span
          v-if="collapsible"
          class="settings-group__chevron"
          :class="{ 'settings-group__chevron--open': isOpen }"
        />
      </span>
      <span v-if="description" class="settings-group__description text-body-13">
        {{ description }}
      </span>
    </component>

    <div v-if="isOpen" class="settings-group__card">
      <slot />
    </div>
  </div>
</template>

<style scoped>
.settings-group {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.settings-group__header {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 0;
  border: none;
  background: none;
  color: inherit;
  text-align: left;
}
.settings-group__header--button:hover .settings-group__chevron {
  border-color: var(--color);
}

.settings-group__heading {
  display: flex;
  align-items: center;
  gap: 12px;
}

.settings-group__title {
  color: var(--color);
}

.settings-group__description {
  color: var(--text-secondary);
  max-width: 440px;
}

/* Та же нарисованная в CSS «галочка», что и у выпадающего списка. */
.settings-group__chevron {
  width: 7px;
  height: 7px;
  border: solid var(--text-secondary);
  border-width: 0 1.5px 1.5px 0;
  transform: translateY(-2px) rotate(45deg);
  transition: transform 0.15s ease-in-out, border-color 0.15s ease-in-out;
}
.settings-group__chevron--open {
  transform: translateY(2px) rotate(-135deg);
}

.settings-group__card {
  display: flex;
  flex-direction: column;
  padding: 24px;
  border-radius: 8px;
  background: var(--card-bg);
  border: 1px solid var(--overlay-strong);
}
</style>
