<script setup lang="ts">
// Плашка «Карточки на паузе» вверху главного окна. Паузу ставят в трее или в меню карточки;
// без плашки легко забыть, почему карточки перестали появляться.
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import ActionButton from "./ActionButton.vue";
import { t } from "../i18n";

const paused = ref(false);
let unlisten: UnlistenFn | undefined;

onMounted(async () => {
  unlisten = await listen<boolean>("pause-changed", (event) => {
    paused.value = event.payload;
  });
  paused.value = await invoke<boolean>("get_paused");
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <div v-if="paused" class="pause-banner">
    <span class="pause-banner__label text-body-13-strong">{{ t("pause.bannerLabel") }}</span>
    <span class="pause-banner__divider" />
    <p class="pause-banner__text text-body-13">{{ t("pause.bannerText") }}</p>
    <ActionButton @click="invoke('set_paused', { paused: false })">{{ t("pause.resume") }}</ActionButton>
  </div>
</template>

<style scoped>
/* Спокойный фирменный цвет, а не красный: пауза — не ошибка. Раскладка как у плашки о переводе. */
.pause-banner {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
  padding: 8px 32px;
  background: var(--accent-color-tint);
  border-bottom: 1px solid var(--overlay-strong);
}

.pause-banner__label {
  flex-shrink: 0;
  color: var(--color);
  white-space: nowrap;
}

.pause-banner__divider {
  flex-shrink: 0;
  align-self: stretch;
  width: 1px;
  background: var(--overlay-strong);
}

.pause-banner__text {
  flex: 1;
  margin: 0;
  color: var(--text-secondary);
}
</style>
