<script setup lang="ts">
// Значок «?» рядом со значением или примером: по нажатию показывает их перевод во всплывающей
// подсказке. Перенесено из расширения (Translation.vue, режим tooltip).
//
// Перевод запрашивается только по нажатию. У многозначного слова на странице бывает
// 20–40 значений и примеров, и переводить их все при открытии значило бы тратить запросы
// на строки, которые никто не раскроет.
import { nextTick, onBeforeUnmount, ref, watch } from "vue";
import { t } from "../i18n";
import { currentFailureReason, reportFailure, type TranslateFailureReason } from "../translate/failureNotice";
import { translate } from "../translate/translateText";

const props = defineProps<{
  text: string
  translationLanguage: string
}>();

const isOpen = ref(false);
const loading = ref(false);
const result = ref("");
// Почему перевода нет: исчерпан дневной лимит запасного переводчика или сервисы недоступны.
const failureReason = ref<TranslateFailureReason>();
const rootEl = ref<HTMLElement>();
const tooltipEl = ref<HTMLElement>();
// Сдвиг подсказки по горизонтали, чтобы она не вылезала за край страницы.
const shift = ref(0);

// Строка значения переиспользуется при смене слова, поэтому старый перевод нужно сбросить.
watch(() => [props.text, props.translationLanguage], () => {
  isOpen.value = false;
  result.value = "";
  failureReason.value = undefined;
});

async function load() {
  loading.value = true;
  failureReason.value = undefined;
  const requested = props.text;
  try {
    const translated = await translate(requested, props.translationLanguage);
    if (props.text === requested) result.value = translated;
  }
  catch {
    if (props.text === requested) {
      failureReason.value = currentFailureReason();
      reportFailure(failureReason.value);
    }
  }
  finally {
    loading.value = false;
    // Перевод длиннее слова «Переводим…», поэтому подсказка выросла: её положение
    // у края страницы нужно пересчитать.
    if (isOpen.value) keepInside();
  }
}

function tooltipText() {
  if (result.value) return result.value;
  if (loading.value) return t("tooltip.translating");
  if (failureReason.value === "quota") return t("tooltip.quota");
  if (failureReason.value === "unavailable") return t("common.translationUnavailable");
  return "";
}

// Подсказка центрируется над значком. Если при этом она выходит за край прокручиваемой
// области, сдвигаем её обратно; стрелка остаётся над значком.
async function keepInside() {
  shift.value = 0;
  await nextTick();
  const tooltip = tooltipEl.value;
  if (!tooltip) return;
  const bounds = (rootEl.value?.closest(".shell__content") ?? document.documentElement).getBoundingClientRect();
  const rect = tooltip.getBoundingClientRect();
  const margin = 16;
  if (rect.right > bounds.right - margin)
    shift.value = bounds.right - margin - rect.right;
  else if (rect.left < bounds.left + margin)
    shift.value = bounds.left + margin - rect.left;
}

function onOutsideClick(event: MouseEvent) {
  if (rootEl.value && !rootEl.value.contains(event.target as Node))
    isOpen.value = false;
}

watch(isOpen, (open) => {
  if (open) document.addEventListener("click", onOutsideClick);
  else document.removeEventListener("click", onOutsideClick);
});

onBeforeUnmount(() => document.removeEventListener("click", onOutsideClick));

function toggle() {
  isOpen.value = !isOpen.value;
  if (!isOpen.value) return;
  keepInside();
  if (!result.value && !loading.value) load();
}
</script>

<template>
  <span ref="rootEl" class="trt">
    <button type="button" class="trt__icon text-micro-11" :aria-label="t('card.showTranslation')" @click="toggle">
      ?
    </button>

    <Transition name="trt-fade">
      <span
        v-if="isOpen"
        ref="tooltipEl"
        class="trt__tooltip text-body-13-italic"
        role="tooltip"
        :style="{ '--shift': `${shift}px` }"
      >
        {{ tooltipText() }}
      </span>
    </Transition>
  </span>
</template>

<style scoped>
.trt {
  position: relative;
  display: inline-flex;
  align-items: center;
  margin-left: 6px;
  vertical-align: baseline;
}

/* Компонент "tooltip" из Figma: кружок 16×16 рядом со значением или примером. */
.trt__icon {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  color: var(--text-secondary);
  border: none;
  background: var(--overlay-strong);
  transition: background-color 0.15s ease, color 0.15s ease;
  outline: none;
}
.trt__icon:hover {
  background: var(--accent-color-tint);
  color: var(--accent-color-hover);
}
.trt__icon:focus-visible {
  box-shadow: 0 0 0 2px var(--accent-color-tint);
}

.trt__tooltip {
  position: absolute;
  left: 50%;
  bottom: calc(100% + 8px);
  transform: translateX(calc(-50% + var(--shift, 0px)));
  width: max-content;
  min-width: 120px;
  max-width: min(420px, 60vw);
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--surface-color);
  color: var(--color);
  border: 1px solid var(--overlay-strong);
  box-shadow: var(--float-shadow);
  text-transform: none;
  white-space: normal;
  word-break: break-word;
  user-select: text;
  z-index: 50;
}

/* Стрелка остаётся над значком, даже если саму подсказку сдвинули от края. */
.trt__tooltip::after {
  content: "";
  position: absolute;
  top: 100%;
  left: calc(50% - var(--shift, 0px));
  transform: translateX(-50%);
  border-left: 7px solid transparent;
  border-right: 7px solid transparent;
  border-top: 7px solid var(--surface-color);
}

.trt-fade-enter-active,
.trt-fade-leave-active {
  transition: opacity 0.12s ease;
}
.trt-fade-enter-from,
.trt-fade-leave-to {
  opacity: 0;
}
</style>
