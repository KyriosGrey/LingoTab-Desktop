<script setup lang="ts">
// Значок из набора src/icons.ts. Размер задаёт родитель через width/height, цвет — через color.
import { ICONS, type IconName } from "../icons";

defineProps<{ name: IconName }>();
</script>

<template>
  <!-- Разметка значков постоянная и лежит в коде программы, поэтому v-html здесь безопасен. -->
  <svg viewBox="0 0 24 24" aria-hidden="true" v-html="ICONS[name]" />
</template>
