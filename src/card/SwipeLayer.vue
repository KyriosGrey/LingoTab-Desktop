<script setup lang="ts">
// Слой под карточкой: виден, когда карточку смахивают вбок. Подпись стоит на открывшейся стороне.
import { t } from "../i18n";

defineProps<{
  action: "close" | "pause";
  // С какой стороны открылся слой: start — карточку тянут вправо, end — влево.
  side: "start" | "end";
  // Карточку дотянули до порога: отпускание выполнит действие.
  armed: boolean;
}>();
</script>

<template>
  <div
    class="swipe-layer"
    :class="[`swipe-layer--${action}`, `swipe-layer--${side}`, { 'swipe-layer--armed': armed }]"
  >
    <span class="swipe-layer__label text-body-13">
      <svg v-if="action === 'close'" viewBox="0 0 24 24" aria-hidden="true">
        <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
      </svg>
      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
        <path fill="currentColor" d="M6 19h4V5H6zm8-14v14h4V5z" />
      </svg>
      {{ action === "close" ? t("card.close") : t("swipe.pause") }}
    </span>
  </div>
</template>

<style scoped>
/* Слой под карточкой при смахивании. Окно прозрачное, поэтому полупрозрачные цвета
   кладутся поверх сплошного фона карточки, иначе сквозь слой был бы виден рабочий стол. */
.swipe-layer {
  position: absolute;
  inset: 12px;
  display: flex;
  align-items: center;
  padding: 0 28px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--surface-color);
  color: var(--text-secondary);
  transition: background 0.15s ease-out, color 0.15s ease-out;
}
.swipe-layer--start {
  justify-content: flex-start;
}
.swipe-layer--end {
  justify-content: flex-end;
}
.swipe-layer--close.swipe-layer--armed {
  background: linear-gradient(var(--overlay-strong), var(--overlay-strong)), var(--surface-color);
  color: var(--color);
}
.swipe-layer--pause.swipe-layer--armed {
  background: linear-gradient(var(--swipe-pause-color), var(--swipe-pause-color)), var(--surface-color);
  color: var(--color);
}

.swipe-layer__label {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  transition: transform 0.15s cubic-bezier(0.2, 0.9, 0.3, 1.4);
}
.swipe-layer--armed .swipe-layer__label {
  transform: scale(1.15);
}
.swipe-layer__label svg {
  width: 22px;
  height: 22px;
}
</style>
