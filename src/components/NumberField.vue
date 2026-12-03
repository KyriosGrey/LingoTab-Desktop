<script setup lang="ts">
const props = defineProps<{
  modelValue: number
  min: number
  max: number
  step?: number
  unit: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: number]
}>()

// Значение применяется, когда поле теряет фокус или нажат Enter, и всегда
// возвращается в допустимые границы: пустое поле или мусор заменяются минимумом.
function onChange(event: Event) {
  const input = event.target as HTMLInputElement
  const parsed = Math.round(Number(input.value))
  const value = Number.isFinite(parsed) ? Math.min(props.max, Math.max(props.min, parsed)) : props.min
  input.value = String(value)
  emit('update:modelValue', value)
}
</script>

<template>
  <label class="number-field text-body-13">
    <input
      class="number-field__input text-body-13"
      type="number"
      :value="modelValue"
      :min="min"
      :max="max"
      :step="step ?? 1"
      @change="onChange"
    >
    <span class="number-field__unit">{{ unit }}</span>
  </label>
</template>

<style scoped>
.number-field {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

/* Как выпадающий список и кнопки ActionButton рядом: высота 34, текст text-body-13, та же рамка и фон. */
.number-field__input {
  width: 88px;
  height: 34px;
  padding: 0 12px;
  border-radius: 4px;
  border: 1px solid var(--overlay-strong);
  background: var(--overlay-weak);
  color: var(--color);
  user-select: text;
  transition: background-color 0.15s ease-in-out, border-color 0.15s ease-in-out;
}
.number-field__input:hover {
  background: var(--overlay-strong);
}
.number-field__input:focus {
  outline: none;
  border-color: var(--accent-color-hover);
}

.number-field__unit {
  min-width: 28px;
  color: var(--text-secondary);
}
</style>
