<script setup lang="ts">
// Ползунок с фиксированными точками: значение перескакивает по шагам, под дорожкой
// стоят отметки, справа показано текущее значение.
import { computed, ref, watch } from "vue";

const props = defineProps<{
  modelValue: number
  min: number
  max: number
  step: number
  unit: string
  label: string
}>();

const emit = defineEmits<{
  "update:modelValue": [value: number]
}>();

// Пока ползунок тянут, меняется только число рядом с ним. Само значение применяется,
// когда кнопку мыши отпустили: иначе масштаб окна менялся бы прямо под курсором,
// и ползунок убегал бы из-под него.
const draft = ref(props.modelValue);
watch(() => props.modelValue, (value) => (draft.value = value));

const ticks = computed(() => {
  const values: number[] = [];
  for (let value = props.min; value <= props.max; value += props.step) values.push(value);
  return values;
});

// Доля дорожки слева от бегунка, для закрашенной части.
const fill = computed(() => `${((draft.value - props.min) / (props.max - props.min)) * 100}%`);

function onInput(event: Event) {
  draft.value = Number((event.target as HTMLInputElement).value);
}

function onChange() {
  if (draft.value !== props.modelValue) emit("update:modelValue", draft.value);
}
</script>

<template>
  <div class="slider">
    <div class="slider__track-wrap">
      <input
        class="slider__input"
        type="range"
        :min="min"
        :max="max"
        :step="step"
        :value="draft"
        :aria-label="label"
        :style="{ '--fill': fill }"
        @input="onInput"
        @change="onChange"
      >
      <div class="slider__ticks" aria-hidden="true">
        <span
          v-for="tick of ticks"
          :key="tick"
          class="slider__tick"
          :class="{ 'slider__tick--passed': tick <= draft }"
        />
      </div>
    </div>
    <span class="slider__value text-body-16">{{ draft }}{{ unit }}</span>
  </div>
</template>

<style scoped>
.slider {
  display: flex;
  align-items: center;
  gap: 12px;
}

.slider__track-wrap {
  position: relative;
  width: 200px;
  height: 28px;
}

/* Бегунок шириной 16 пикселей ходит не от края до края, а со сдвигом в полбегунка,
   поэтому отметки под дорожкой отступают от краёв на те же 8 пикселей. */
.slider__input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 16px;
  margin: 0;
  background: transparent;
  appearance: none;
  -webkit-appearance: none;
  cursor: pointer;
}
.slider__input:focus {
  outline: none;
}

.slider__input::-webkit-slider-runnable-track {
  height: 4px;
  border-radius: 2px;
  background: linear-gradient(
    to right,
    var(--accent-color) 0,
    var(--accent-color) var(--fill),
    var(--overlay-strong) var(--fill),
    var(--overlay-strong) 100%
  );
}

.slider__input::-webkit-slider-thumb {
  width: 16px;
  height: 16px;
  margin-top: -6px;
  border-radius: 50%;
  border: 2px solid var(--accent-color);
  background: var(--surface-color);
  appearance: none;
  -webkit-appearance: none;
  transition: box-shadow 0.13s ease-in-out;
}
.slider__input:hover::-webkit-slider-thumb,
.slider__input:focus-visible::-webkit-slider-thumb {
  box-shadow: 0 0 0 4px var(--accent-color-tint);
}

.slider__ticks {
  position: absolute;
  left: 8px;
  right: 8px;
  bottom: 2px;
  display: flex;
  justify-content: space-between;
  pointer-events: none;
}

.slider__tick {
  width: 2px;
  height: 6px;
  margin: 0 -1px;
  border-radius: 1px;
  background: var(--overlay-strong);
}
.slider__tick--passed {
  background: var(--accent-color-hover);
}

.slider__value {
  min-width: 48px;
  text-align: right;
  font-variant-numeric: tabular-nums;
  color: var(--color);
}
</style>
