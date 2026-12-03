<script setup lang="ts">
// Раздел «Компоненты» стайлгайда: общие компоненты из src/components со всеми основными
// состояниями. Названия — как у компонентов в Figma (страница Desktop).
// Компоненты, которым нужно ядро программы (Tauri), здесь не работают — они перечислены внизу.
import { ref } from "vue";
import ActionButton from "../components/ActionButton.vue";
import Checkbox from "../components/Checkbox.vue";
import EmptyState from "../components/EmptyState.vue";
import GrammarReference from "../components/GrammarReference.vue";
import Icon from "../components/Icon.vue";
import IconButton from "../components/IconButton.vue";
import InfoTip from "../components/InfoTip.vue";
import Modal from "../components/Modal.vue";
import NumberField from "../components/NumberField.vue";
import PrimaryButton from "../components/PrimaryButton.vue";
import RepetitionStrip from "../components/RepetitionStrip.vue";
import SearchInput from "../components/SearchInput.vue";
import Section from "../components/Section.vue";
import Select from "../components/Select.vue";
import SentenceQuiz from "../components/SentenceQuiz.vue";
import SettingsGroup from "../components/SettingsGroup.vue";
import Sidebar, { type SidebarGroup, type SidebarItem } from "../components/Sidebar.vue";
import Skeleton from "../components/Skeleton.vue";
import StepSlider from "../components/StepSlider.vue";
import Toggle from "../components/Toggle.vue";
import TranslateFailureBanner from "../components/TranslateFailureBanner.vue";
import type { WordMark, WordMarks } from "../marks";
import type { HintData } from "../sentences/packs";
import { failureReason, hasFailure } from "../translate/failureNotice";

// Элементы управления
const toggleOn = ref(true);
const toggleOff = ref(false);
const checked = ref(true);
const unchecked = ref(false);
const selectValue = ref("slide-side");
const selectOptions = [
  { value: "slide-up", text: "Выезд снизу" },
  { value: "slide-side", text: "Выезд сбоку" },
  { value: "fade", text: "Плавное проявление" },
  { value: "pop", text: "Увеличение" },
  { value: "none", text: "Без анимации" },
];
const minutes = ref(10);
const scale = ref(100);
const search = ref("");
const searchFilled = ref("harvest");

// Упражнение
const quiz: HintData = {
  sentenceWithBlank: "He [____] about our appointment.",
  options: [
    { text: "must forget", isCorrect: false, explanation: "Настоящее время: так говорят о том, что должно произойти, а не о прошлом." },
    { text: "must have forgotten", isCorrect: true, explanation: "Must have + V3 — уверенное предположение о прошлом." },
    { text: "should have forgotten", isCorrect: false, explanation: "Should have + V3 — упрёк: «следовало бы», а не предположение." },
  ],
};
const quizKey = ref(0);

// Полоска повторения: свои переводы, чтобы «Показать перевод» работал без ядра программы.
const marks = ref<WordMarks>({ learning: [], learned: ["diligent", "anxious", "conscientiousness", "inspire"], ignored: [] });
const ownTranslations = {
  diligent: "усердный, прилежный",
  anxious: "тревожный",
  conscientiousness: "добросовестность; сознательность; честность; совестливость; добросовестное отношение к делу",
  inspire: "вдохновлять",
};
function onMark(word: string, mark: WordMark | "none") {
  const next = { ...marks.value, learned: marks.value.learned.filter((item) => item !== word) };
  if (mark !== "none") next[mark] = [...next[mark], word];
  marks.value = next;
}
function resetMarks() {
  marks.value = { learning: [], learned: ["diligent", "anxious", "conscientiousness", "inspire"], ignored: [] };
}

// Боковое меню
const sidebarGroups: SidebarGroup[] = [{
  items: [
    { key: "word", title: "Изучение слов", icon: "word" },
    { key: "marks", title: "Мой список слов", icon: "marks", badge: 22 },
    { key: "sentences", title: "Предложения", icon: "sentences", children: [
      { key: "practice", title: "Тренировка", badge: "57/100" },
      { key: "packs", title: "Наборы", badge: 3 },
    ] },
    { key: "history", title: "Недавние слова", icon: "history" },
    { key: "sources", title: "Источники слов", icon: "sources" },
  ],
}];
const sidebarFooter: SidebarItem[] = [
  { key: "settings", title: "Настройки", icon: "settings" },
  { key: "updates", title: "История обновлений", icon: "updates" },
];
const sidebarActive = ref("sentences");
const sidebarChild = ref("practice");
const sidebarCollapsed = ref(false);

// Плашка ошибки перевода (переменная общая, поэтому кнопкой, а не сразу)
function showFailure(reason: "quota" | "unavailable") {
  failureReason.value = reason;
  hasFailure.value = true;
}

const modalOpen = ref(false);
const referenceOpen = ref(false);
</script>

<template>
  <div class="parts">
    <!-- ========== Кнопки ========== -->
    <div class="parts__block">
      <h3 class="text-heading-18">Кнопки</h3>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Button/Primary · PrimaryButton.vue</span>
        <div class="parts__items">
          <PrimaryButton>Проверить</PrimaryButton>
          <PrimaryButton><Icon name="eye" class="parts__btn-icon" /> Показать перевод</PrimaryButton>
          <PrimaryButton disabled>Неактивная</PrimaryButton>
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Button/Action · ActionButton.vue</span>
        <div class="parts__items">
          <ActionButton>Добавить слово</ActionButton>
          <ActionButton><Icon name="refresh" /> Проверить обновления</ActionButton>
          <ActionButton disabled>Неактивная</ActionButton>
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Word/Action Button · IconButton.vue — подсказка при наведении</span>
        <div class="parts__items">
          <IconButton icon="import" label="Импорт" />
          <IconButton icon="exportJson" label="Экспорт в .json" />
          <IconButton icon="ai" label="Запрос для ИИ" />
          <IconButton icon="folder" label="Неактивная" disabled />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Tooltip · атрибут data-tip (наведите)</span>
        <div class="parts__items">
          <button class="parts__tip-target text-body-13" data-tip="Сверху по центру">сверху</button>
          <button class="parts__tip-target text-body-13" data-tip-pos="bottom" data-tip="Снизу">снизу</button>
          <button class="parts__tip-target text-body-13" data-tip-pos="left" data-tip="Слева">слева</button>
          <button class="parts__tip-target text-body-13" data-tip-align="start" data-tip="По левому краю кнопки">start</button>
          <button class="parts__tip-target text-body-13" data-tip-align="end" data-tip="По правому краю кнопки">end</button>
        </div>
      </div>
    </div>

    <!-- ========== Элементы управления ========== -->
    <div class="parts__block">
      <h3 class="text-heading-18">Элементы управления</h3>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Toggle · Toggle.vue</span>
        <div class="parts__items">
          <Toggle v-model="toggleOn" />
          <Toggle v-model="toggleOff" />
          <Toggle :model-value="true" disabled />
          <Toggle :model-value="false" disabled />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Checkbox · Checkbox.vue</span>
        <div class="parts__items">
          <Checkbox v-model="checked">GMAT</Checkbox>
          <Checkbox v-model="unchecked">SAT</Checkbox>
          <Checkbox :model-value="true" disabled>Неактивный</Checkbox>
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Select · Select.vue</span>
        <div class="parts__items">
          <Select v-model="selectValue" :options="selectOptions" class="parts__select" />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Number Field · NumberField.vue</span>
        <div class="parts__items">
          <NumberField v-model="minutes" :min="1" :max="240" unit="мин" />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Step Slider · StepSlider.vue</span>
        <div class="parts__items">
          <StepSlider v-model="scale" :min="70" :max="150" :step="10" unit="%" label="Масштаб" />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Search Input · SearchInput.vue</span>
        <div class="parts__items parts__items--wide">
          <SearchInput v-model="search" placeholder="Найти слово" />
          <SearchInput v-model="searchFilled" placeholder="Найти слово" />
          <SearchInput model-value="" placeholder="Неактивный" disabled />
        </div>
      </div>
    </div>

    <!-- ========== Блоки ========== -->
    <div class="parts__block">
      <h3 class="text-heading-18">Блоки</h3>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Settings Group + Settings Row · SettingsGroup.vue, Section.vue</span>
        <SettingsGroup title="Программа" description="Оформление, язык, запуск вместе с Windows и папка с данными.">
          <Section title="Полоска повторения" description="Показывает над словом случайное выученное слово для повторения. На карточки не влияет.">
            <template #bar><Toggle v-model="toggleOn" /></template>
          </Section>
          <Section title="Анимация появления" description="Как карточка появляется на экране.">
            <template #bar><Select v-model="selectValue" :options="selectOptions" class="parts__select" /></template>
          </Section>
        </SettingsGroup>
        <SettingsGroup title="Тонкая настройка" description="Сворачиваемая группа: щёлкните по заголовку." collapsible>
          <Section title="Время на экране" description="Через сколько секунд карточка исчезает сама.">
            <template #bar><NumberField v-model="minutes" :min="1" :max="60" unit="с" /></template>
          </Section>
        </SettingsGroup>
      </div>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Info Tip · InfoTip.vue</span>
        <InfoTip>Набор — это файл JSON. Его можно импортировать или просто положить в папку наборов.</InfoTip>
      </div>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Empty State · EmptyState.vue</span>
        <EmptyState icon="marks" title="Здесь пока пусто" text="Добавляйте слова кнопкой с закладкой на странице слова или на карточке.">
          <PrimaryButton>Открыть изучение слов</PrimaryButton>
        </EmptyState>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Skeleton · Skeleton.vue</span>
        <div class="parts__items">
          <Skeleton width="230px" height="24px" />
          <Skeleton width="120px" height="16px" />
        </div>
      </div>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Banner/Translate Error · TranslateFailureBanner.vue</span>
        <div class="parts__items">
          <ActionButton @click="showFailure('unavailable')">Сервисы недоступны</ActionButton>
          <ActionButton @click="showFailure('quota')">Исчерпан лимит</ActionButton>
        </div>
        <TranslateFailureBanner />
      </div>
    </div>

    <!-- ========== Слова и предложения ========== -->
    <div class="parts__block">
      <h3 class="text-heading-18">Слова и предложения</h3>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Repetition Strip · RepetitionStrip.vue — действия работают на примерах</span>
        <RepetitionStrip
          :marks="marks"
          exclude="harvest"
          language="ru"
          :user-lists="[]"
          :own-translations="ownTranslations"
          @mark="onMark"
        />
        <div class="parts__items">
          <ActionButton v-if="!marks.learned.length" @click="resetMarks">Вернуть примеры</ActionButton>
          <span v-if="!marks.learned.length" class="parts__note text-body-13">Выученных слов нет — полоски нет.</span>
        </div>
      </div>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Quiz · SentenceQuiz.vue — страница «Предложения»</span>
        <SentenceQuiz :key="`page-${quizKey}`" :hint="quiz" />
      </div>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Quiz · SentenceQuiz.vue compact — карточка</span>
        <div class="parts__card-like">
          <SentenceQuiz :key="`card-${quizKey}`" :hint="quiz" compact />
        </div>
        <div class="parts__items">
          <ActionButton @click="quizKey++">Начать упражнения заново</ActionButton>
        </div>
      </div>
    </div>

    <!-- ========== Навигация и окна ========== -->
    <div class="parts__block">
      <h3 class="text-heading-18">Навигация и окна</h3>

      <div class="parts__row parts__row--column">
        <span class="parts__label text-caption-12">Sidebar · Sidebar.vue — кнопка у логотипа сворачивает меню</span>
        <div class="parts__sidebar">
          <Sidebar
            :groups="sidebarGroups"
            :footer-items="sidebarFooter"
            :active="sidebarActive"
            :active-child="sidebarChild"
            :collapsed="sidebarCollapsed"
            @select="sidebarActive = $event"
            @select-child="(_, child) => (sidebarChild = child)"
            @update:collapsed="sidebarCollapsed = $event"
          />
        </div>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Modal · Modal.vue</span>
        <div class="parts__items">
          <ActionButton @click="modalOpen = true">Открыть окно</ActionButton>
        </div>
        <Modal v-model="modalOpen" title="Изменить слово" subtitle="Свой перевод и примеры работают без интернета.">
          <p class="parts__note text-body-13">Содержимое окна. Закрывается крестиком, по клику на затемнение и клавишей Esc.</p>
        </Modal>
      </div>

      <div class="parts__row">
        <span class="parts__label text-caption-12">Справка · GrammarReference.vue — выезжает справа</span>
        <div class="parts__items">
          <ActionButton @click="referenceOpen = !referenceOpen"><Icon name="word" /> Открыть справку</ActionButton>
        </div>
        <GrammarReference v-if="referenceOpen" tense="Modal Verbs" language="ru" @close="referenceOpen = false" />
      </div>
    </div>

    <div class="parts__block">
      <h3 class="text-heading-18">Не показаны здесь</h3>
      <ul class="parts__list text-body-13">
        <li><b>Плашка паузы</b> (PauseBanner.vue) и <b>перевод по «?»</b> (TranslationTooltip.vue) — работают только внутри программы: им нужно ядро.</li>
        <li><b>«Открыть справку»</b>, <b>переключатель подсказок</b> на странице «Предложения» и <b>радиокнопки наборов</b> — в Figma это компоненты (Reference Link, Hints Control, Radio), а в программе они написаны прямо на странице SentencesView.vue, отдельных компонентов у них нет.</li>
      </ul>
    </div>
  </div>
</template>

<style scoped>
.parts {
  display: flex;
  flex-direction: column;
  gap: 40px;
}

.parts__block {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.parts__block h3 {
  margin: 0 0 8px;
}

.parts__row {
  display: grid;
  grid-template-columns: 260px 1fr;
  gap: 24px;
  align-items: center;
  padding: 16px 0;
  border-bottom: 1px solid var(--overlay-weak);
}
.parts__row--column {
  grid-template-columns: 1fr;
  gap: 12px;
}

.parts__label {
  color: var(--text-tertiary);
}

.parts__items {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 16px;
}
.parts__items--wide > * {
  flex: 1;
  min-width: 200px;
}

.parts__btn-icon {
  width: 16px;
  height: 16px;
}

.parts__select {
  width: 200px;
}

.parts__tip-target {
  padding: 6px 12px;
  border-radius: 4px;
  border: 1px dashed var(--overlay-strong);
  background: none;
  color: var(--text-secondary);
}

.parts__note {
  margin: 0;
  color: var(--text-secondary);
}

/* Подложка как у карточки-уведомления, чтобы компактное упражнение смотрелось на своём месте. */
.parts__card-like {
  max-width: 376px;
  padding: 18px 20px 20px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--surface-color);
}

/* Меню в окошке высотой с главное окно программы. */
.parts__sidebar {
  display: flex;
  height: 560px;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid var(--overlay-strong);
}

.parts__list {
  margin: 0;
  padding-left: 20px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  color: var(--text-secondary);
}
.parts__list b {
  color: var(--color);
  font-weight: 600;
}
</style>
