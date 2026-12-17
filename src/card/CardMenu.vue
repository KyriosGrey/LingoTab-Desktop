<script setup lang="ts">
// Меню карточки по правой кнопке: пауза, изменить место карточки или вернуть её в угол по умолчанию.
// Где его открыть, решает карточка (CardView, openMenu); здесь — сами пункты.
import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";

defineProps<{ x: number, y: number }>();
const emit = defineEmits<{ close: [] }>();

// Ядро поставит паузу и закроет эту карточку.
function pauseCards() {
  emit("close");
  invoke("set_paused", { paused: true });
}

function changePosition() {
  emit("close");
  // Ядро закроет эту карточку и откроет окно, которое можно перетаскивать.
  invoke("start_card_positioning");
}

function resetPosition() {
  emit("close");
  invoke("reset_card_position");
}
</script>

<template>
  <div
    class="card__menu"
    :style="{ left: `${Math.max(x, 8)}px`, top: `${Math.max(y, 8)}px` }"
    @click.stop
    @dblclick.stop
  >
    <button class="card__menu-item text-body-13" @click="pauseCards">{{ t("pause.cardMenu") }}</button>
    <button class="card__menu-item text-body-13" @click="changePosition">{{ t("position.change") }}</button>
    <button class="card__menu-item text-body-13" @click="resetPosition">{{ t("position.resetLong") }}</button>
  </div>
</template>

<style scoped>
/* Меню по правой кнопке. Рисуется внутри карточки: за её пределы окно не выходит. */
.card__menu {
  position: absolute;
  z-index: 2;
  display: flex;
  flex-direction: column;
  width: 222px;
  padding: 4px;
  border-radius: 8px;
  background: var(--surface-color);
  border: 1px solid var(--overlay-strong);
  box-shadow: var(--float-shadow);
}

.card__menu-item {
  padding: 8px 10px;
  border: none;
  border-radius: 4px;
  background: none;
  color: var(--color);
  text-align: left;
  white-space: nowrap;
}
.card__menu-item:hover {
  background: var(--overlay-strong);
}
</style>
