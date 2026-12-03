<script setup lang="ts">
// Полоска «Повторение» над словом на странице «Изучение слов» (компонент "Repetition Strip"
// в Figma, 29.11.2026). Показывает случайное слово из «Выучил»; перевод спрятан до нажатия.
// Действия как на карточке повторения: вернуть в изучаемые, скрыть, убрать из «Выучил».
// После любого действия и по кнопке ⟳ подставляется другое выученное слово.
// Если выученных слов нет, полоски нет.
import { computed, ref, watch } from "vue";
import ActionButton from "./ActionButton.vue";
import Icon from "./Icon.vue";
import Skeleton from "./Skeleton.vue";
import { t } from "../i18n";
import type { WordMark, WordMarks } from "../marks";
import { translateWord } from "../translate/translateText";
import { findOwnTranslation, type OwnTranslations, type UserList } from "../userLists";

const props = defineProps<{
  marks: WordMarks
  // Слово, открытое на странице: его не предлагаем повторить.
  exclude: string
  language: string
  userLists: UserList[]
  ownTranslations: OwnTranslations
}>();

const emit = defineEmits<{
  mark: [word: string, mark: WordMark | "none"]
}>();

const candidates = computed(() => props.marks.learned.filter((word) => word !== props.exclude.toLowerCase()));
const word = ref<string>();

function pick() {
  const list = candidates.value;
  // Другое слово, если есть из чего выбрать.
  const pool = list.length > 1 ? list.filter((item) => item !== word.value) : list;
  word.value = pool.length ? pool[Math.floor(Math.random() * pool.length)] : undefined;
}

// Слово ушло из «Выучил» (отметили здесь или в другом месте) — берём следующее.
watch(candidates, (list) => {
  if (!word.value || !list.includes(word.value)) pick();
}, { immediate: true });

const revealed = ref(false);
const translation = ref<string>();
const failed = ref(false);
let abort: AbortController | undefined;

watch(word, () => {
  abort?.abort();
  revealed.value = false;
  translation.value = undefined;
  failed.value = false;
});

async function reveal() {
  const current = word.value;
  if (!current) return;
  revealed.value = true;
  // Свой перевод пользователя важнее сетевого и не требует интернета.
  const own = findOwnTranslation(current, props.userLists, props.ownTranslations);
  if (own) {
    translation.value = own;
    return;
  }
  const controller = new AbortController();
  abort = controller;
  try {
    const result = await translateWord(current, props.language, controller.signal);
    if (!controller.signal.aborted) translation.value = result;
  }
  catch {
    if (!controller.signal.aborted) failed.value = true;
  }
}

function mark(value: WordMark | "none") {
  if (word.value) emit("mark", word.value, value);
}
</script>

<template>
  <div v-if="word" class="repetition">
    <span class="repetition__label text-micro-11">{{ t("repetition.label") }}</span>
    <span class="repetition__divider" />
    <span class="repetition__word text-heading-24">{{ word }}</span>
    <span class="repetition__dash text-body-13">—</span>

    <ActionButton v-if="!revealed" class="repetition__show" @click="reveal">
      <Icon name="eye" />
      {{ t("card.showTranslation") }}
    </ActionButton>
    <Skeleton v-else-if="!translation && !failed" width="160px" height="16px" />
    <!-- Длинный перевод обрезается многоточием, полный — в подсказке при наведении. -->
    <span v-else class="repetition__translation text-body-16" :title="translation">
      {{ translation ?? t("common.translationUnavailable") }}
    </span>

    <div class="repetition__actions">
      <button class="repetition__icon" data-tip-pos="bottom" :data-tip="t('action.backToLearning')" :aria-label="t('action.backToLearning')" @click="mark('learning')">
        <Icon name="bookmarkAdd" />
      </button>
      <button class="repetition__icon" data-tip-pos="bottom" :data-tip="t('action.ignore')" :aria-label="t('action.ignore')" @click="mark('ignored')">
        <Icon name="eyeOff" />
      </button>
      <button class="repetition__icon" data-tip-pos="bottom" :data-tip="t('action.remove')" :aria-label="t('action.remove')" @click="mark('none')">
        <Icon name="minusCircle" />
      </button>
      <button class="repetition__icon" data-tip-pos="bottom" data-tip-align="end" :data-tip="t('repetition.another')" :aria-label="t('repetition.another')" @click="pick">
        <Icon name="refresh" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.repetition {
  display: flex;
  align-items: center;
  gap: 16px;
  min-height: 52px;
  padding: 8px 8px 8px 14px;
  border-radius: 8px;
  border: 1px solid var(--accent-color-hover);
  background: var(--accent-color-tint);
}

.repetition__label {
  flex-shrink: 0;
  color: var(--text-tertiary);
  text-transform: uppercase;
}

.repetition__divider {
  flex-shrink: 0;
  width: 1px;
  height: 24px;
  background: var(--swipe-pause-color);
}

.repetition__word {
  flex-shrink: 0;
  color: var(--color);
  /* С заглавной буквы, как основное слово на странице. */
  text-transform: capitalize;
  user-select: text;
}

.repetition__dash {
  flex-shrink: 0;
  color: var(--text-tertiary);
}

/* Второстепенная кнопка: подпись и значок серые, как в макете. */
.repetition__show {
  flex-shrink: 0;
  color: var(--text-secondary);
}

.repetition__translation {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: var(--text-secondary);
  user-select: text;
}

/* Значки как на карточке-уведомлении (компонент "Card/Icon Button"). */
.repetition__actions {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
  margin-left: auto;
}
.repetition__icon {
  display: inline-flex;
  padding: 4px;
  border: none;
  border-radius: 4px;
  background: var(--overlay-weak);
  color: var(--color);
  transition: background-color 0.13s ease-in-out;
}
.repetition__icon:hover {
  background: var(--overlay-strong);
}
.repetition__icon svg {
  width: 18px;
  height: 18px;
}
</style>
