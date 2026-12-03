<script setup lang="ts">
import { getCurrentWindow } from "@tauri-apps/api/window";
import CardPositionView from "./CardPositionView.vue";
import CardView from "./CardView.vue";
import MainView from "./MainView.vue";

// Одна и та же страница открывается в трёх окнах; какое именно — видно по имени окна.
const label = getCurrentWindow().label;
</script>

<template>
  <CardView v-if="label === 'card'" />
  <CardPositionView v-else-if="label === 'card-position'" />
  <MainView v-else />
</template>
