<script setup lang="ts">
// Боковое меню главного окна (макет «Sidebar» в Figma). Сверху строка с логотипом и кнопкой
// сворачивания, ниже основные пункты, внизу — «Настройки» и «История обновлений».
// Сворачивается до значков и разворачивается до значков с подписями.
import { t } from "../i18n";
import type { IconName } from "../icons";
import Icon from "./Icon.vue";
// Аватар-маскот (макет 30.11.2026): обрезка по лицу из исходной картинки, 160×160.
import mascotAvatar from "../assets/mascot-avatar.jpg";

export interface SidebarItem {
  key: string
  title: string
  icon: IconName
  // Необязательный счётчик справа от подписи.
  badge?: number
  // Фиолетовая точка «есть новое» (у «Истории обновлений», когда вышла новая версия).
  dot?: boolean
  // Подпункты: разделы внутри страницы. Показываются под пунктом, пока он выбран.
  children?: SidebarChild[]
}

export interface SidebarChild {
  key: string
  title: string
  badge?: number | string
}

export interface SidebarGroup {
  // Подпись группы; у первой группы её нет.
  title?: string
  items: SidebarItem[]
}

defineProps<{
  groups: SidebarGroup[]
  // Пункты, прижатые к низу меню.
  footerItems: SidebarItem[]
  active: string
  // Выбранный подпункт активной страницы.
  activeChild?: string
  collapsed: boolean
}>();

defineEmits<{
  select: [key: string]
  selectChild: [key: string, childKey: string]
  "update:collapsed": [value: boolean]
}>();
</script>

<template>
  <aside class="sidebar" :class="{ 'sidebar--collapsed': collapsed }">
    <!-- Строка с логотипом продолжает верхнюю полосу окна: за пустое место окно можно тащить. -->
    <div class="sidebar__brand" data-tauri-drag-region>
      <img class="sidebar__logo" :src="mascotAvatar" alt="" draggable="false" data-tauri-drag-region>
      <span class="sidebar__name text-logo-20" data-tauri-drag-region>LingoTab</span>
      <button
        class="sidebar__toggle"
        :title="collapsed ? t('nav.expand') : t('nav.collapse')"
        :aria-label="collapsed ? t('nav.expand') : t('nav.collapse')"
        @click="$emit('update:collapsed', !collapsed)"
      >
        <Icon name="collapse" class="sidebar__icon" />
      </button>
    </div>

    <nav class="sidebar__nav">
      <div v-for="(group, index) of groups" :key="index" class="sidebar__group">
        <p v-if="group.title" class="sidebar__group-title text-body-13-strong">{{ group.title }}</p>
        <template v-for="item of group.items" :key="item.key">
          <button
            class="sidebar__item text-nav-14"
            :class="{ 'sidebar__item--active': item.key === active }"
            :title="collapsed ? item.title : undefined"
            :aria-current="item.key === active ? 'page' : undefined"
            @click="$emit('select', item.key)"
          >
            <Icon :name="item.icon" class="sidebar__icon" />
            <span class="sidebar__label">{{ item.title }}</span>
            <span v-if="item.badge" class="sidebar__badge text-body-13">{{ item.badge }}</span>
          </button>

          <!-- Подпункты видны только у выбранной страницы и только в развёрнутом меню. -->
          <div v-if="item.children && item.key === active && !collapsed" class="sidebar__children">
            <button
              v-for="child of item.children"
              :key="child.key"
              class="sidebar__child text-body-13"
              :class="{ 'sidebar__child--active': child.key === activeChild }"
              @click="$emit('selectChild', item.key, child.key)"
            >
              <span class="sidebar__label">{{ child.title }}</span>
              <span v-if="child.badge !== undefined" class="sidebar__badge">{{ child.badge }}</span>
            </button>
          </div>
        </template>
      </div>
    </nav>

    <div class="sidebar__footer">
      <template v-for="item of footerItems" :key="item.key">
        <button
          class="sidebar__item text-nav-14"
          :class="{ 'sidebar__item--active': item.key === active }"
          :title="collapsed ? item.title : undefined"
          :aria-current="item.key === active ? 'page' : undefined"
          @click="$emit('select', item.key)"
        >
          <Icon :name="item.icon" class="sidebar__icon" />
          <span class="sidebar__label">{{ item.title }}</span>
          <span v-if="item.dot" class="sidebar__dot" />
        </button>

        <div v-if="item.children && item.key === active && !collapsed" class="sidebar__children">
          <button
            v-for="child of item.children"
            :key="child.key"
            class="sidebar__child text-body-13"
            :class="{ 'sidebar__child--active': child.key === activeChild }"
            @click="$emit('selectChild', item.key, child.key)"
          >
            <span class="sidebar__label">{{ child.title }}</span>
          </button>
        </div>
      </template>

    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  gap: 20px;
  flex-shrink: 0;
  width: 232px;
  height: 100%;
  background: var(--sidebar-color);
  border-right: 1px solid var(--overlay-weak);
  transition: width 0.18s ease-in-out;
  overflow: hidden;
}
.sidebar--collapsed {
  width: 64px;
}

/* Высота как у верхней полосы окна, чтобы их нижние линии совпадали. */
.sidebar__brand {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
  height: 60px;
  padding: 0 12px;
  border-bottom: 1px solid var(--overlay-weak);
}

.sidebar__logo {
  flex-shrink: 0;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  object-fit: cover;
}

.sidebar__name {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
}

.sidebar__toggle {
  display: inline-flex;
  flex-shrink: 0;
  padding: 2px;
  border: none;
  border-radius: 4px;
  background: none;
  color: var(--text-tertiary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.sidebar__toggle:hover {
  background: var(--overlay-weak);
  color: var(--color);
}
.sidebar__toggle .sidebar__icon {
  transition: transform 0.18s ease-in-out;
}
.sidebar--collapsed .sidebar__toggle .sidebar__icon {
  transform: rotate(180deg);
}

.sidebar__nav {
  display: flex;
  flex-direction: column;
  gap: 30px;
  flex: 1;
  min-height: 0;
  padding: 0 12px;
  overflow-y: auto;
  overflow-x: hidden;
}

.sidebar__group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.sidebar__group-title {
  margin: 0 0 4px;
  padding: 0 10px;
  color: var(--text-tertiary);
  white-space: nowrap;
}

/* Пункт меню — компонент "Nav Item" из макета: у выбранного мягкая заливка без рамки. */
.sidebar__item {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  height: 40px;
  padding: 0 9px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  text-align: left;
  white-space: nowrap;
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.sidebar__item:hover:not(.sidebar__item--active) {
  background-color: var(--overlay-weak);
  color: var(--color);
}
.sidebar__item--active {
  background: var(--accent-color-tint);
  color: var(--color);
}

/* Подпункты — второстепенный уровень: мельче, без рамки, с тонкой линией слева,
   которая показывает, что они относятся к пункту над ними. */
.sidebar__children {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin: 2px 0 6px 19px;
  padding-left: 12px;
  border-left: 1px solid var(--overlay-strong);
}

.sidebar__child {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 30px;
  padding: 0 10px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  text-align: left;
  white-space: nowrap;
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.sidebar__child:hover {
  background-color: var(--overlay-weak);
  color: var(--color);
}
.sidebar__child--active {
  color: var(--color);
  background-color: var(--overlay-weak);
}

.sidebar__icon {
  flex-shrink: 0;
  width: 20px;
  height: 20px;
}

.sidebar__label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.sidebar__badge {
  color: var(--text-tertiary);
}

/* Точка «есть новое» — в углу значка, чтобы не отнимать место у подписи. */
.sidebar__item {
  position: relative;
}
.sidebar__dot {
  position: absolute;
  top: 8px;
  left: 26px;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--accent-color);
  box-shadow: 0 0 0 2px var(--sidebar-color);
}

.sidebar__footer {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-top: 1px solid var(--overlay-weak);
}

/* В свёрнутом виде остаются только значки: подписи плавно исчезают, а не обрезаются.
   В строке логотипа остаётся одна кнопка «Развернуть меню». */
.sidebar__name,
.sidebar__logo,
.sidebar__label,
.sidebar__badge,
.sidebar__group-title {
  transition: opacity 0.12s ease-in-out;
}
.sidebar--collapsed .sidebar__name,
.sidebar--collapsed .sidebar__label,
.sidebar--collapsed .sidebar__badge {
  opacity: 0;
  pointer-events: none;
}
.sidebar--collapsed .sidebar__logo,
.sidebar--collapsed .sidebar__name {
  display: none;
}
.sidebar--collapsed .sidebar__brand {
  justify-content: center;
}
/* Подпись группы в свёрнутом меню превращается в разделитель. */
.sidebar--collapsed .sidebar__group-title {
  height: 1px;
  margin: 6px 8px 8px;
  padding: 0;
  overflow: hidden;
  color: transparent;
  background: var(--overlay-weak);
}
</style>
