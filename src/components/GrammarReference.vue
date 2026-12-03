<script setup lang="ts">
// Панель «Справка» по грамматике: выезжает справа поверх страницы «Тренировка»
// (макет 29.11.2026, «Screen · Предложения · Тренировка · … · справка открыта»).
// Тексты тем перенесены из расширения (TenseCardsPanel.vue) и написаны по-русски.
// С 30.11.2026 справка показывается на языке интерфейса: готовые переводы всех тем лежат
// в sentences/tenseCards/translations/<код>.json и подгружаются только при открытии панели.
// Запасной путь — для языка без готового перевода: русские блоки с пометкой trRu переводятся
// на лету на язык перевода из настроек (как в расширении) и сохраняются на диск.
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import Icon from "./Icon.vue";
import Select from "./Select.vue";
import Skeleton from "./Skeleton.vue";
import { t, uiLanguage } from "../i18n";
import { translate } from "../translate/translateText";
import { tenseCardsMap, tenseOptions } from "../sentences/tenseCards";
import { normalizeTense } from "../sentences/tenseCards/normalize";
import type { Example, TenseCardSet, TextLike } from "../sentences/tenseCards/types";

const props = defineProps<{
  // Время текущего предложения: справка открывается на этой теме.
  tense?: string
  // Язык перевода из настроек.
  language: string
}>();

const emit = defineEmits<{
  close: []
}>();

const selected = ref<string>(normalizeTense(props.tense));
watch(() => props.tense, (tense) => (selected.value = normalizeTense(tense)));

// Готовые переводы справки по языкам интерфейса; русский — исходные тексты.
const TRANSLATIONS = import.meta.glob<{ default: Record<string, TenseCardSet> }>([
  "../sentences/tenseCards/translations/*.json",
  // ru.json — образец для переводчиков, в программе русский берётся из исходных тем.
  "!../sentences/tenseCards/translations/ru.json",
]);
const translationFile = (code: string) => (code === "ru" ? undefined : TRANSLATIONS[`../sentences/tenseCards/translations/${code}.json`]);
const translatedSet = ref<Record<string, TenseCardSet>>();
// Пока файл перевода загружается, карточки не показываем, чтобы не мелькнул русский текст.
const loadingSet = ref(false);
watch(uiLanguage, async (code) => {
  translatedSet.value = undefined;
  const file = translationFile(code);
  if (!file) return;
  loadingSet.value = true;
  try {
    const loaded = (await file()).default;
    if (uiLanguage.value === code) translatedSet.value = loaded;
  }
  finally {
    loadingSet.value = false;
  }
}, { immediate: true });

const cards = computed<TenseCardSet>(() =>
  translatedSet.value?.[selected.value] ?? tenseCardsMap[selected.value] ?? tenseCardsMap[normalizeTense()]);

const target = computed(() => props.language.toLowerCase());
// Перевод на лету нужен только языку интерфейса без готового перевода.
const needsTranslation = computed(() =>
  uiLanguage.value !== "ru" && !translationFile(uiLanguage.value) && target.value !== "ru");

function block(value?: TextLike) {
  if (!value) return { text: "", trRu: false };
  return typeof value === "string" ? { text: value, trRu: false } : value;
}

// Все русские тексты темы, которые нужно перевести.
function translatable(set: TenseCardSet): string[] {
  const texts: string[] = [];
  const consider = (value?: TextLike) => {
    const b = block(value);
    if (b.text && b.trRu) texts.push(b.text);
  };
  const examples = (list: Example[]) => list.forEach((example) => consider(example.ru));
  consider(set.explain.title);
  consider(set.explain.description);
  consider(set.explain.focusNote);
  examples(set.explain.examples);
  set.mistakes.mistakes.forEach((mistake) => {
    consider(mistake.title);
    consider(mistake.note);
  });
  consider(set.whenToUse.title);
  for (const side of [set.whenToUse.comparison.left, set.whenToUse.comparison.right]) {
    examples(side.examples);
    consider(side.note);
  }
  return [...new Set(texts)];
}

const translated = ref<Record<string, string>>({});
// Тексты, которые ещё переводятся: на их месте серая заглушка.
const pending = ref(new Set<string>());
let controller: AbortController | undefined;

// По одному запросу за раз: двадцать запросов разом сервис перевода может отклонить.
// Если перевод не удался, остаётся русский текст — это лучше пустой карточки.
async function loadTranslations() {
  controller?.abort();
  translated.value = {};
  pending.value = new Set();
  if (!needsTranslation.value) return;
  const own = new AbortController();
  controller = own;
  const texts = translatable(cards.value);
  pending.value = new Set(texts);
  for (const text of texts) {
    if (own.signal.aborted) return;
    try {
      const result = await translate(text, target.value, own.signal, "ru");
      if (own.signal.aborted) return;
      translated.value = { ...translated.value, [text]: result };
    }
    catch {
      if (own.signal.aborted) return;
    }
    const left = new Set(pending.value);
    left.delete(text);
    pending.value = left;
  }
}

watch([selected, target, needsTranslation], loadTranslations, { immediate: true });

function isPending(value?: TextLike) {
  const b = block(value);
  return Boolean(b.trRu && needsTranslation.value && pending.value.has(b.text));
}

function text(value?: TextLike) {
  const b = block(value);
  if (!b.trRu || !needsTranslation.value) return b.text;
  return translated.value[b.text] || b.text;
}

// В данных расширения строки ошибок начинаются с эмодзи ❌ / ✅; у нас вместо них значки ✕ / ✓.
function stripMark(line: string) {
  return line.replace(/^[\s❌✅]+/u, "");
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") emit("close");
}
onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
  controller?.abort();
});
</script>

<template>
  <aside class="reference" :aria-label="t('reference.title')">
    <header class="reference__header">
      <h2 class="reference__title text-heading-18">{{ t("reference.title") }}</h2>
      <Select v-model="selected" class="reference__select" :options="tenseOptions" />
      <button
        class="reference__close"
        data-tip-pos="bottom"
        data-tip-align="end"
        :data-tip="t('card.close')"
        :aria-label="t('card.close')"
        @click="emit('close')"
      >
        <Icon name="close" />
      </button>
    </header>

    <div v-if="!loadingSet" class="reference__body tiny-scrollbar">
      <!-- Объяснение -->
      <section class="reference__card">
        <Skeleton v-if="isPending(cards.explain.title)" width="260px" height="24px" />
        <h3 v-else class="reference__card-title text-heading-18">{{ text(cards.explain.title) }}</h3>

        <Skeleton v-if="isPending(cards.explain.description)" width="100%" height="48px" />
        <p v-else class="reference__description text-body-13">{{ text(cards.explain.description) }}</p>

        <div class="reference__focus text-body-13-italic">
          <Skeleton v-if="isPending(cards.explain.focusNote)" width="100%" height="32px" />
          <template v-else>{{ text(cards.explain.focusNote) }}</template>
        </div>

        <div class="reference__formula">
          <span class="reference__formula-label text-caption-12">{{ t("reference.formula") }}</span>
          <span class="reference__formula-value text-mono-13">{{ cards.explain.formula }}</span>
        </div>

        <div class="reference__examples">
          <div v-for="(example, index) of cards.explain.examples" :key="index" class="reference__example">
            <span class="reference__example-en text-body-16">{{ example.en }}</span>
            <template v-if="example.ru">
              <Skeleton v-if="isPending(example.ru)" width="220px" height="16px" />
              <span v-else class="reference__example-ru text-body-13">{{ text(example.ru) }}</span>
            </template>
          </div>
        </div>
      </section>

      <!-- Типичные ошибки -->
      <section class="reference__card">
        <h3 class="reference__card-title text-heading-18">{{ t("reference.mistakes") }}</h3>
        <template v-for="(mistake, index) of cards.mistakes.mistakes" :key="index">
          <div v-if="index > 0" class="reference__divider" />
          <div class="reference__mistake">
            <Skeleton v-if="isPending(mistake.title)" width="220px" height="16px" />
            <span v-else class="reference__mistake-title text-body-13-strong">{{ text(mistake.title) }}</span>
            <span class="reference__wrong text-body-16">✕&nbsp; {{ stripMark(mistake.wrong) }}</span>
            <span class="reference__right text-body-16">✓&nbsp; {{ stripMark(mistake.right) }}</span>
            <Skeleton v-if="isPending(mistake.note)" width="100%" height="32px" />
            <span v-else class="reference__note text-body-13">{{ text(mistake.note) }}</span>
          </div>
        </template>
      </section>

      <!-- Как выбрать -->
      <section class="reference__card">
        <Skeleton v-if="isPending(cards.whenToUse.title)" width="240px" height="24px" />
        <h3 v-else class="reference__card-title text-heading-18">{{ text(cards.whenToUse.title) }}</h3>

        <div class="reference__triggers">
          <span v-for="(trigger, index) of cards.whenToUse.triggers" :key="index" class="reference__tag text-body-13">
            {{ block(trigger.text).text }}
          </span>
        </div>

        <div
          v-for="side of [cards.whenToUse.comparison.left, cards.whenToUse.comparison.right]"
          :key="side.title"
          class="reference__side"
        >
          <span class="reference__side-title text-body-13-strong">{{ side.title }}</span>
          <div v-for="(example, index) of side.examples" :key="index" class="reference__example">
            <span class="reference__example-en text-body-16">{{ example.en }}</span>
            <template v-if="example.ru">
              <Skeleton v-if="isPending(example.ru)" width="220px" height="16px" />
              <span v-else class="reference__example-ru text-body-13">{{ text(example.ru) }}</span>
            </template>
          </div>
          <template v-if="side.note">
            <Skeleton v-if="isPending(side.note)" width="100%" height="32px" />
            <span v-else class="reference__note text-body-13">{{ text(side.note) }}</span>
          </template>
        </div>
      </section>
    </div>
  </aside>
</template>

<style scoped>
/* Панель справа под верхней полосой окна (60 px), ширина 440 — как в макете. Ниже окна правки
   слова (Modal, z-index 2), чтобы «Добавить слово» открывалось поверх неё. */
.reference {
  position: fixed;
  top: 60px;
  right: 0;
  bottom: 0;
  z-index: 1;
  display: flex;
  flex-direction: column;
  width: 440px;
  background: var(--surface-color);
  border-left: 1px solid var(--overlay-strong);
  box-shadow: -4px 0 16px var(--float-shadow-color);
}

.reference__header {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px 24px 16px;
}

.reference__title {
  flex: 1;
  margin: 0;
  color: var(--color);
}

.reference__select {
  width: 160px;
  flex-shrink: 0;
}

.reference__close {
  display: inline-flex;
  padding: 0;
  border: none;
  background: none;
  color: var(--text-secondary);
  transition: color 0.13s ease-in-out;
}
.reference__close:hover {
  color: var(--color);
}
.reference__close svg {
  width: 24px;
  height: 24px;
}

.reference__body {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 0 24px 24px;
  overflow-y: auto;
  user-select: text;
}

.reference__card {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 24px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--card-bg);
}

.reference__card-title,
.reference__description {
  margin: 0;
}
.reference__card-title {
  color: var(--color);
}
.reference__description {
  color: var(--text-secondary);
}

.reference__focus {
  padding: 10px 12px;
  border-radius: 6px;
  background: var(--overlay-weak);
  color: var(--color);
}

.reference__formula {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.reference__formula-label {
  color: var(--text-tertiary);
}
.reference__formula-value {
  color: var(--color);
  /* В некоторых темах формул несколько, каждая с новой строки. */
  white-space: pre-line;
}

.reference__examples {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

/* Пример с фиолетовой полоской слева, как примеры на странице слова. */
.reference__example {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding-left: 12px;
  border-left: 2px solid var(--accent-color);
}
.reference__example-en {
  color: var(--color);
}
.reference__example-ru,
.reference__note {
  color: var(--text-secondary);
}

.reference__divider {
  height: 1px;
  background: var(--overlay-weak);
}

.reference__mistake {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.reference__mistake-title,
.reference__side-title {
  color: var(--color);
}
.reference__wrong {
  color: var(--error-color);
}
.reference__right {
  color: var(--success-color);
}

/* Метки-маркеры (компонент "Tag"). */
.reference__triggers {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.reference__tag {
  padding: 2px 8px;
  border-radius: 4px;
  background: var(--overlay-weak);
  color: var(--text-secondary);
}

.reference__side {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
</style>
