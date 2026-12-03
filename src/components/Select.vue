<script setup lang="ts">
// Выпадающий список. Свой, а не системный <select>: в расширении стоял системный, потому что
// свой список там обрезался краем окна; в программе такой проблемы нет.
// Открытый список выглядит как меню карточки по правой кнопке. Он рисуется поверх всего окна
// (Teleport в body), поэтому его не обрезает прокручиваемая страница настроек.
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'

type Value = any

interface Option {
  value: Value
  text: string | number
}

interface Props {
  modelValue: Value
  title?: string
  options?: Option[]
}

const props = withDefaults(defineProps<Props>(), {
  title: '',
  options: () => [],
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: Value): void
}>()

const MENU_GAP = 4
const MENU_MAX_HEIGHT = 280
const WINDOW_EDGE = 8

const trigger = ref<HTMLButtonElement>()
const menuEl = ref<HTMLElement>()
const open = ref(false)
// Пункт, подсвеченный стрелками клавиатуры или курсором.
const active = ref(-1)
const place = ref({ left: 0, top: 0, minWidth: 0, maxHeight: MENU_MAX_HEIGHT, upward: false })

const selectedIndex = computed(() => props.options.findIndex((option) => option.value === props.modelValue))
const selectedText = computed(() => props.options[selectedIndex.value]?.text ?? '')

// Список открывается под полем, а если снизу не хватает места — над ним.
function measure() {
  const rect = trigger.value!.getBoundingClientRect()
  const below = window.innerHeight - rect.bottom - MENU_GAP - WINDOW_EDGE
  const above = rect.top - MENU_GAP - WINDOW_EDGE
  const wanted = Math.min(MENU_MAX_HEIGHT, props.options.length * 36 + 10)
  const upward = below < wanted && above > below
  place.value = {
    left: rect.left,
    top: upward ? rect.top - MENU_GAP : rect.bottom + MENU_GAP,
    minWidth: rect.width,
    maxHeight: Math.min(MENU_MAX_HEIGHT, upward ? above : below),
    upward,
  }
}

async function openMenu() {
  if (open.value) return
  measure()
  active.value = Math.max(selectedIndex.value, 0)
  open.value = true
  document.addEventListener('mousedown', onOutside, true)
  document.addEventListener('scroll', onScroll, true)
  window.addEventListener('resize', closeMenu)
  window.addEventListener('blur', closeMenu)
  await nextTick()
  // Широкий список не должен вылезать за правый край окна.
  const menu = menuEl.value
  if (menu) {
    const overflow = menu.getBoundingClientRect().right - (window.innerWidth - WINDOW_EDGE)
    if (overflow > 0) place.value.left = Math.max(WINDOW_EDGE, place.value.left - overflow)
  }
  scrollActiveIntoView()
}

function closeMenu() {
  if (!open.value) return
  open.value = false
  document.removeEventListener('mousedown', onOutside, true)
  document.removeEventListener('scroll', onScroll, true)
  window.removeEventListener('resize', closeMenu)
  window.removeEventListener('blur', closeMenu)
}

function choose(index: number) {
  const option = props.options[index]
  closeMenu()
  if (option && option.value !== props.modelValue) emit('update:modelValue', option.value)
}

function onOutside(event: MouseEvent) {
  const target = event.target as Node
  if (menuEl.value?.contains(target) || trigger.value?.contains(target)) return
  closeMenu()
}

// Прокрутка страницы закрывает список (он бы «отклеился» от поля), прокрутка самого списка — нет.
function onScroll(event: Event) {
  if (menuEl.value?.contains(event.target as Node)) return
  closeMenu()
}

function scrollActiveIntoView() {
  menuEl.value?.children[active.value]?.scrollIntoView({ block: 'nearest' })
}

function move(step: number) {
  const count = props.options.length
  if (!count) return
  active.value = (active.value + step + count) % count
  scrollActiveIntoView()
}

function onKeydown(event: KeyboardEvent) {
  if (!open.value) {
    if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(event.key)) {
      event.preventDefault()
      openMenu()
    }
    return
  }
  switch (event.key) {
    case 'ArrowDown':
      event.preventDefault()
      move(1)
      break
    case 'ArrowUp':
      event.preventDefault()
      move(-1)
      break
    case 'Enter':
    case ' ':
      event.preventDefault()
      choose(active.value)
      break
    case 'Escape':
      event.preventDefault()
      closeMenu()
      break
    case 'Tab':
      closeMenu()
      break
  }
}

onBeforeUnmount(closeMenu)
</script>

<template>
  <button
    ref="trigger"
    type="button"
    class="select-field text-body-13"
    :class="{ 'select-field--open': open }"
    :title="title"
    aria-haspopup="listbox"
    :aria-expanded="open"
    @click="open ? closeMenu() : openMenu()"
    @keydown="onKeydown"
  >
    <span class="select-field__text">{{ selectedText }}</span>
    <svg class="select-field__chevron" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M6 9l6 6 6-6" />
    </svg>
  </button>

  <Teleport to="body">
    <Transition name="select-menu">
      <div
        v-if="open"
        ref="menuEl"
        class="select-menu text-body-13 tiny-scrollbar"
        :class="{ 'select-menu--up': place.upward }"
        role="listbox"
        :style="{
          left: `${place.left}px`,
          top: `${place.top}px`,
          minWidth: `${place.minWidth}px`,
          maxHeight: `${place.maxHeight}px`,
        }"
      >
        <div
          v-for="(option, index) of options"
          :key="option.value"
          class="select-menu__item"
          :class="{ 'select-menu__item--active': index === active }"
          role="option"
          :aria-selected="index === selectedIndex"
          @mouseenter="active = index"
          @click="choose(index)"
        >
          <span>{{ option.text }}</span>
          <svg v-if="index === selectedIndex" class="select-menu__check" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M5 12l5 5L20 7" />
          </svg>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
/* Поле — в одном ряду с кнопками ActionButton («Тест», «Изменить»): та же высота, рамка
   и тот же стиль текста text-body-13 (13/500), что у кнопок и меню карточки.
   Назван "select-field", а не "select": вызывающие иногда передают класс "select" для размеров. */
.select-field {
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  max-width: 100%;
  min-width: 160px;
  height: 34px;
  padding: 0 10px 0 12px;
  border-radius: 4px;
  border: 1px solid var(--overlay-strong);
  background: var(--overlay-weak);
  color: var(--color);
  text-align: left;
  cursor: pointer;
  transition: background-color 0.15s ease-in-out, border-color 0.15s ease-in-out;
}
.select-field:hover {
  background: var(--overlay-strong);
}
.select-field:focus-visible,
.select-field--open {
  outline: none;
  border-color: var(--accent-color-hover);
}

.select-field__text {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.select-field__chevron {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  fill: none;
  stroke: var(--text-secondary);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: transform 0.15s ease-in-out;
}
.select-field--open .select-field__chevron {
  transform: rotate(180deg);
}

/* Открытый список — как меню карточки (CardView .card__menu). */
.select-menu {
  position: fixed;
  z-index: 1000;
  display: flex;
  flex-direction: column;
  padding: 4px;
  overflow-y: auto;
  border-radius: 8px;
  background: var(--surface-color);
  border: 1px solid var(--overlay-strong);
  box-shadow: var(--float-shadow);
}
/* Список над полем растёт вверх от точки top. */
.select-menu--up {
  transform: translateY(-100%);
}

.select-menu__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-shrink: 0;
  padding: 8px 10px;
  border-radius: 4px;
  color: var(--color);
  white-space: nowrap;
  cursor: pointer;
}
.select-menu__item--active {
  background: var(--overlay-strong);
}

/* Галочка выбранного пункта. Цвет задан в index.css (--select-check-color): в тёмной теме
   фирменный цвет осветлён, иначе он теряется на тёмном фоне; в светлой — обычный фирменный. */
.select-menu__check {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  fill: none;
  stroke: var(--select-check-color);
  stroke-width: 2.25;
  stroke-linecap: round;
  stroke-linejoin: round;
}

/* Короткое проявление при открытии: 0,12 с со сдвигом на 4 пикселя от поля. */
.select-menu-enter-active {
  transition: opacity 0.12s ease-out, translate 0.12s ease-out;
}
.select-menu-enter-from {
  opacity: 0;
  translate: 0 -4px;
}
.select-menu--up.select-menu-enter-from {
  translate: 0 4px;
}
</style>
