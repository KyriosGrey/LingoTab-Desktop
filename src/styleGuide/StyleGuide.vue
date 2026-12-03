<script setup lang="ts">
// Стайлгайд программы: всё, из чего собран интерфейс, на одной странице — для сверки с Figma
// и проверки после правок. Имена совпадают с переменными и стилями текста Figma
// (файл LingoTab-Design, страница Desktop). Добавили цвет, стиль текста, значок или
// компонент в программу — добавьте и сюда.
import { nextTick, onMounted, ref } from "vue";
import Icon from "../components/Icon.vue";
import GuideComponents from "./GuideComponents.vue";
import { ICONS, type IconName } from "../icons";

// Переменные Figma (коллекция "Desktop") и соответствующие им CSS-переменные программы.
const colorGroups: { title: string, items: [figma: string, css: string][] }[] = [
  { title: "Фоны", items: [
    ["bg/window", "--window-color"],
    ["bg/sidebar", "--sidebar-color"],
    ["bg/surface", "--surface-color"],
    ["bg/group", "--card-bg"],
    ["bg/input", "--bg-color"],
    ["bg/skeleton", "--skeleton-color"],
  ] },
  { title: "Текст", items: [
    ["text/primary", "--color"],
    ["text/secondary", "--text-secondary"],
    ["text/tertiary", "--text-tertiary"],
    ["text/on-accent", "--on-accent-color"],
    ["text/next-btn", "--next-btn-text"],
    ["text/band", "--band-text-color"],
  ] },
  { title: "Подложки и рамки", items: [
    ["overlay/weak", "--overlay-weak"],
    ["overlay/strong", "--overlay-strong"],
    ["overlay/scrim", "--scrim-color"],
    ["shadow/float", "--float-shadow-color"],
  ] },
  { title: "Акцент", items: [
    ["accent/default", "--accent-color"],
    ["accent/hover", "--accent-color-hover"],
    ["accent/tint", "--accent-color-tint"],
    ["accent/check", "--select-check-color"],
    ["accent/swipe-pause", "--swipe-pause-color"],
  ] },
  { title: "Кнопки и переключатели", items: [
    ["button/primary-bg", "--primary-btn-bg"],
    ["button/primary-border", "--primary-btn-border"],
    ["toggle/track-off", "--toggle-track-off"],
  ] },
  { title: "Статусы", items: [
    ["status/success", "--success-color"],
    ["status/success-tint", "--success-tint"],
    ["status/success-border", "--success-border"],
    ["status/error", "--error-color"],
    ["status/error-tint", "--error-tint"],
    ["status/error-border", "--error-border"],
    ["banner/error-bg", "--banner-error-bg"],
    ["banner/error-text", "--banner-error-text"],
  ] },
];

const radii: [figma: string, px: number][] = [["radius/sm", 4], ["radius/md", 6], ["radius/lg", 8]];

// Стили текста Figma ("Desktop/…") и классы программы.
const textStyles: [figma: string, cls: string, sample: string][] = [
  ["Display/56", "text-display-56", "Harvest"],
  ["Heading/32", "text-heading-32", "Он, должно быть, забыл о встрече."],
  ["Heading/24", "text-heading-24", "Справка по грамматике"],
  ["Heading/18", "text-heading-18", "Версия 1.0.0"],
  ["Body/16", "text-body-16", "Основной текст: значения, строки списков, названия настроек"],
  ["Body/15", "text-body-15", "Перевод на карточке, варианты ответа"],
  ["Body/13", "text-body-13", "Пояснения, подписи, второстепенный текст"],
  ["Body/13 Strong", "text-body-13-strong", "Заголовок ошибки в справке"],
  ["Body/13 Italic", "text-body-13-italic", "Фокус на функции: разрешение, приказ, способность"],
  ["Caption/12", "text-caption-12", "Строка состояния, подсказки у значков"],
  ["Micro/11", "text-micro-11", "Повторение"],
  ["Nav/14", "text-nav-14", "Изучение слов"],
  ["Logo/20", "text-logo-20", "LingoTab"],
  ["Mono/13", "text-mono-13", "Subject + will + base verb"],
];

const iconNames = Object.keys(ICONS) as IconName[];

// Тема разделов «Текст», «Значки» и «Компоненты». Цвета всегда показаны в обеих темах.
const light = ref(false);

// Значения переменных, как их видит браузер в каждой из тем.
const darkPanel = ref<HTMLElement>();
const lightPanel = ref<HTMLElement>();
const values = ref<Record<string, { dark: string, light: string }>>({});
const textSpecs = ref<Record<string, string>>({});

onMounted(async () => {
  await nextTick();
  const read = (el: HTMLElement | undefined, name: string) => el ? getComputedStyle(el).getPropertyValue(name).trim() : "";
  const result: Record<string, { dark: string, light: string }> = {};
  for (const group of colorGroups) {
    for (const [, css] of group.items) result[css] = { dark: read(darkPanel.value, css), light: read(lightPanel.value, css) };
  }
  values.value = result;

  const specs: Record<string, string> = {};
  for (const [, cls] of textStyles) {
    const el = document.querySelector<HTMLElement>(`[data-spec="${cls}"]`);
    if (!el) continue;
    const style = getComputedStyle(el);
    specs[cls] = `${style.fontSize} / ${style.lineHeight} · ${style.fontWeight}${style.fontStyle === "italic" ? " italic" : ""} · ${style.fontFamily.split(",")[0].replace(/['"]/g, "")}`;
  }
  textSpecs.value = specs;
});
</script>

<template>
  <div class="guide">
    <header class="guide__header">
      <div>
        <h1 class="text-heading-32">LingoTab Desktop — стайлгайд</h1>
        <p class="guide__lead text-body-13">
          Имена совпадают с переменными и стилями текста в Figma (страница Desktop). Только для разработки, в программу не входит.
        </p>
      </div>
      <button class="guide__theme text-body-13" @click="light = !light">
        Тема текста, значков и компонентов: {{ light ? "светлая" : "тёмная" }}
      </button>
    </header>

    <nav class="guide__nav text-body-13">
      <a href="#colors">Цвета</a>
      <a href="#text">Текст</a>
      <a href="#icons">Значки</a>
      <a href="#components">Компоненты</a>
    </nav>

    <!-- ========== Цвета ========== -->
    <section id="colors" class="guide__section">
      <h2 class="text-heading-24">Цвета</h2>
      <p class="guide__lead text-body-13">
        Обе темы сразу: слева тёмная (режим Dark в Figma), справа светлая (Light). Под образцом — имя в Figma, CSS-переменная и её значение.
      </p>

      <div class="guide__themes">
        <div v-for="theme of ['dark', 'light'] as const" :key="theme" :ref="(el) => theme === 'dark' ? (darkPanel = el as HTMLElement) : (lightPanel = el as HTMLElement)" class="guide__theme-panel" :class="{ light: theme === 'light' }">
          <h3 class="guide__theme-title text-heading-18">{{ theme === "dark" ? "Dark" : "Light" }}</h3>
          <div v-for="group of colorGroups" :key="group.title" class="guide__group">
            <h4 class="guide__group-title text-caption-12">{{ group.title }}</h4>
            <div class="guide__swatches">
              <div v-for="[figma, css] of group.items" :key="css" class="guide__swatch">
                <div class="guide__chip">
                  <div class="guide__chip-color" :style="{ background: `var(${css})` }" />
                </div>
                <div class="guide__swatch-text">
                  <span class="text-body-13-strong">{{ figma }}</span>
                  <span class="guide__muted text-mono-13">{{ css }}</span>
                  <span class="guide__muted text-caption-12">{{ values[css]?.[theme] }}</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <h3 class="guide__subtitle text-heading-18">Скругления</h3>
      <div class="guide__radii">
        <div v-for="[figma, px] of radii" :key="figma" class="guide__radius">
          <div class="guide__radius-box" :style="{ borderRadius: `${px}px` }" />
          <span class="text-body-13-strong">{{ figma }}</span>
          <span class="guide__muted text-caption-12">{{ px }} px</span>
        </div>
      </div>
    </section>

    <!-- ========== Текст ========== -->
    <section id="text" class="guide__section guide__panel" :class="{ light }">
      <h2 class="text-heading-24">Текст</h2>
      <p class="guide__lead text-body-13">
        Шкала из 14 стилей. Размеры шрифта в компонентах не задаются — только эти классы.
      </p>
      <div class="guide__type">
        <div v-for="[figma, cls, sample] of textStyles" :key="cls" class="guide__type-row">
          <div class="guide__type-meta">
            <span class="text-body-13-strong">{{ figma }}</span>
            <span class="guide__muted text-mono-13">.{{ cls }}</span>
            <span class="guide__muted text-caption-12">{{ textSpecs[cls] }}</span>
          </div>
          <span :class="cls" :data-spec="cls" class="guide__type-sample">{{ sample }}</span>
        </div>
      </div>
    </section>

    <!-- ========== Значки ========== -->
    <section id="icons" class="guide__section guide__panel" :class="{ light }">
      <h2 class="text-heading-24">Значки</h2>
      <p class="guide__lead text-body-13">
        Набор <code class="text-mono-13">src/icons.ts</code>, компонент <code class="text-mono-13">Icon.vue</code>. Цвет берут от текста, размер задаёт родитель.
      </p>
      <div class="guide__icons">
        <div v-for="name of iconNames" :key="name" class="guide__icon">
          <Icon :name="name" class="guide__icon-svg" />
          <span class="guide__muted text-caption-12">{{ name }}</span>
        </div>
      </div>
    </section>

    <!-- ========== Компоненты ========== -->
    <section id="components" class="guide__section guide__panel" :class="{ light }">
      <h2 class="text-heading-24">Компоненты</h2>
      <p class="guide__lead text-body-13">
        Общие компоненты из <code class="text-mono-13">src/components</code> в основных состояниях. Всё интерактивное: можно нажимать, наводить, переключать.
      </p>
      <GuideComponents />
    </section>
  </div>
</template>

<style>
/* Страница стайлгайда прокручивается, в отличие от окон программы. */
html,
body {
  height: auto;
  min-height: 100%;
  user-select: text;
}
body {
  background: var(--window-color);
  color: var(--color);
}
</style>

<style scoped>
.guide {
  max-width: 1120px;
  margin: 0 auto;
  padding: 40px 32px 80px;
  display: flex;
  flex-direction: column;
  gap: 48px;
}

h1,
h2,
h3,
h4,
p {
  margin: 0;
}

.guide__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 24px;
}
.guide__lead {
  margin-top: 6px;
  color: var(--text-secondary);
}
.guide__muted {
  color: var(--text-tertiary);
}

.guide__theme {
  flex-shrink: 0;
  padding: 8px 12px;
  border-radius: 4px;
  border: 1px solid var(--overlay-strong);
  background: var(--overlay-weak);
  color: var(--color);
  cursor: pointer;
}

.guide__nav {
  display: flex;
  gap: 20px;
  margin-top: -24px;
}
.guide__nav a {
  color: var(--text-secondary);
}

.guide__section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
/* Разделы, которые переключаются между темами: со своим фоном. */
.guide__panel {
  padding: 24px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--window-color);
  color: var(--color);
}

.guide__subtitle {
  margin-top: 16px;
}

/* Две темы рядом: класс .light на панели переопределяет переменные только внутри неё. */
.guide__themes {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 16px;
}
.guide__theme-panel {
  display: flex;
  flex-direction: column;
  gap: 20px;
  padding: 24px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--window-color);
  color: var(--color);
}
.guide__group {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.guide__group-title {
  color: var(--text-tertiary);
  text-transform: uppercase;
}
.guide__swatches {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.guide__swatch {
  display: flex;
  gap: 10px;
  align-items: flex-start;
  min-width: 0;
}
/* Шахматка под образцом, чтобы были видны полупрозрачные цвета. */
.guide__chip {
  flex-shrink: 0;
  width: 40px;
  height: 40px;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid var(--overlay-strong);
  background: repeating-conic-gradient(#808080 0% 25%, transparent 0% 50%) 50% / 10px 10px;
}
.guide__chip-color {
  width: 100%;
  height: 100%;
}
.guide__swatch-text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
  overflow-wrap: anywhere;
}

.guide__radii {
  display: flex;
  gap: 32px;
}
.guide__radius {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.guide__radius-box {
  width: 64px;
  height: 64px;
  margin-bottom: 6px;
  border: 1px solid var(--overlay-strong);
  background: var(--card-bg);
}

.guide__type {
  display: flex;
  flex-direction: column;
}
.guide__type-row {
  display: grid;
  grid-template-columns: 260px 1fr;
  gap: 24px;
  align-items: center;
  padding: 16px 0;
  border-bottom: 1px solid var(--overlay-weak);
}
.guide__type-meta {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.guide__icons {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
  gap: 12px;
}
.guide__icon {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 16px 8px 12px;
  border-radius: 8px;
  border: 1px solid var(--overlay-weak);
  background: var(--card-bg);
}
.guide__icon-svg {
  width: 24px;
  height: 24px;
  color: var(--color);
}
</style>
