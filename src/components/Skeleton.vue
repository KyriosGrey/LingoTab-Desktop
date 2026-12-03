<script setup lang="ts">
withDefaults(defineProps<{
  width: string
  height: string
}>(), {})
</script>

<template>
  <div class="skeleton" :style="{ width, height }" />
</template>

<style scoped>
.skeleton {
  /* Figma bg/skeleton (#62666D 10%), the same in both themes. */
  background: var(--skeleton-color);
  filter: blur(4px);
  flex-shrink: 0;
}
</style>
