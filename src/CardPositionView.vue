<script setup lang="ts">
// Окно «Место карточки»: карточка с уголками по краям, которую можно перетащить мышью
// туда, где она должна появляться. Открывается из меню трея, из меню по правой кнопке
// на карточке и из настроек.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import ActionButton from "./components/ActionButton.vue";
import PrimaryButton from "./components/PrimaryButton.vue";
import { t } from "./i18n";

const appWindow = getCurrentWindow();

// Тянуть можно за любое место карточки, кроме кнопок.
function onMouseDown(event: MouseEvent) {
  if (event.button !== 0 || (event.target as HTMLElement).closest("button")) return;
  appWindow.startDragging();
}

// Запоминает место, где окно стоит сейчас, и закрывает его.
async function save() {
  const position = await appWindow.outerPosition();
  await invoke("save_card_position", { x: position.x, y: position.y });
  appWindow.close();
}

// Возвращает карточку в угол по умолчанию; окно остаётся открытым, чтобы это было видно.
function reset() {
  invoke("reset_card_position");
}
</script>

<template>
  <div class="frame" @keydown.esc="appWindow.close()">
    <!-- Уголки показывают, что карточку сейчас можно двигать. -->
    <span class="corner corner--tl" />
    <span class="corner corner--tr" />
    <span class="corner corner--bl" />
    <span class="corner corner--br" />

    <div class="card" @mousedown="onMouseDown">
      <button class="card__close" data-tip-pos="bottom" data-tip-align="end" :data-tip="t('card.close')" :aria-label="t('card.close')" @click="appWindow.close()">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
        </svg>
      </button>

      <p class="card__title text-heading-18">{{ t("position.windowTitle") }}</p>
      <p class="card__hint text-body-13">{{ t("position.hint") }}</p>

      <div class="card__footer">
        <ActionButton @click="reset">{{ t("position.reset") }}</ActionButton>
        <PrimaryButton @click="save">{{ t("editWord.done") }}</PrimaryButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* Окно того же размера, что у карточки-слова (400×172): карточка 376×148 стоит ровно там,
   где потом появится настоящая. В полях по 12 пикселей вокруг стоят уголки. */
.frame {
  position: relative;
  height: 100%;
  padding: 12px;
}

.corner {
  position: absolute;
  width: 16px;
  height: 16px;
  border: 2px solid var(--accent-color);
}
.corner--tl {
  top: 2px;
  left: 2px;
  border-right: none;
  border-bottom: none;
  border-top-left-radius: 6px;
}
.corner--tr {
  top: 2px;
  right: 2px;
  border-left: none;
  border-bottom: none;
  border-top-right-radius: 6px;
}
.corner--bl {
  bottom: 2px;
  left: 2px;
  border-right: none;
  border-top: none;
  border-bottom-left-radius: 6px;
}
.corner--br {
  bottom: 2px;
  right: 2px;
  border-left: none;
  border-top: none;
  border-bottom-right-radius: 6px;
}

.card {
  position: relative;
  height: 100%;
  padding: 16px 20px 18px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  border-radius: 8px;
  background: var(--surface-color);
  border: 1px dashed var(--accent-color-hover);
  box-shadow: var(--float-shadow);
  cursor: move;
}

.card__close {
  position: absolute;
  top: 16px;
  right: 20px;
  display: inline-flex;
  padding: 2px;
  border: none;
  border-radius: 4px;
  background: none;
  color: var(--text-tertiary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.card__close:hover {
  background: var(--overlay-strong);
  color: var(--color);
}
.card__close svg {
  width: 16px;
  height: 16px;
}

.card__title,
.card__hint {
  margin: 0;
}

.card__hint {
  color: var(--text-secondary);
}

.card__footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: auto;
}
</style>
