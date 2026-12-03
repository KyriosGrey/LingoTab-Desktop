<script setup lang="ts">
// Упражнение «выберите правильный вариант»: предложение с пропуском и варианты ответа.
// Используется и на карточке, и на странице «Предложения». Логика из расширения
// (SmartSentencePractice.vue): ответ засчитан, если выбран верный вариант или сделаны
// две ошибки; тогда верный вариант подсвечивается и пропуск заполняется.
//
// В отличие от расширения, пояснение пишется не под каждым вариантом, а в одном месте
// под всеми вариантами: так карточке не нужно раздвигаться под каждый ответ.
import { computed, ref, watch } from "vue";
import type { HintData, HintOption } from "../sentences/packs";

const props = defineProps<{
  hint: HintData
  // Мельче и плотнее — для карточки.
  compact?: boolean
}>();

const emit = defineEmits<{
  resolved: []
}>();

// Пропуск в предложении. Во встроенном наборе ответ из нескольких слов иногда обозначен
// несколькими пропусками подряд ("We [____] [____] ourselves"), поэтому они считаются одним.
// Отдельных пропусков бывает несколько ("If I [____] the lottery, I [____] a house"):
// тогда у вариантов столько же частей через " / " ("won / would buy"), по одной на пропуск.
const BLANK = /\[_+\](?:\s+\[_+\])*/g;
// Варианты, которые уже нажимали, в порядке нажатия.
const clicked = ref<HintOption[]>([]);

// Новое предложение — упражнение начинается заново.
watch(() => props.hint, () => (clicked.value = []));

const correct = computed(() => props.hint.options.find((option) => option.isCorrect));
const mistakes = computed(() => clicked.value.filter((option) => !option.isCorrect).length);
const resolved = computed(() => clicked.value.some((option) => option.isCorrect) || mistakes.value >= 2);

watch(resolved, (value) => {
  if (value) emit("resolved");
});

// Предложение делится на куски вокруг пропусков, чтобы после ответа подсветить вставленный вариант.
// Между соседними кусками стоит по пропуску.
const pieces = computed(() => props.hint.sentenceWithBlank.split(BLANK));

// Что вписать в каждый пропуск после ответа. Если частей в верном варианте столько же,
// сколько пропусков, — по части в каждый; иначе весь вариант в первый, как раньше.
const fills = computed(() => {
  const answer = correct.value?.text ?? "";
  const blanks = pieces.value.length - 1;
  const answerParts = answer.split(" / ");
  return answerParts.length === blanks ? answerParts : [answer];
});

// Пояснения под вариантами: ко всем нажатым, в порядке нажатия, а если ответ засчитан
// после двух ошибок — ещё и к верному, чтобы было понятно, почему верен именно он.
const explanations = computed(() => {
  const list = [...clicked.value];
  if (resolved.value && correct.value && !list.includes(correct.value)) list.push(correct.value);
  return list.filter((option) => option.explanation);
});

function choose(option: HintOption) {
  if (resolved.value || clicked.value.includes(option)) return;
  clicked.value = [...clicked.value, option];
}

function optionState(option: HintOption) {
  if (option.isCorrect && resolved.value) return "correct";
  if (clicked.value.includes(option)) return option.isCorrect ? "correct" : "incorrect";
  return "";
}
</script>

<template>
  <div class="quiz" :class="{ 'quiz--compact': compact }">
    <p class="quiz__sentence" :class="compact ? 'text-body-15' : 'text-heading-24'">
      <template v-for="(piece, index) of pieces" :key="index">{{ piece }}<template v-if="index < pieces.length - 1"><span v-if="resolved && fills[index]" class="quiz__answer">{{ fills[index] }}</span><span v-else class="quiz__blank">____</span></template></template>
    </p>

    <div class="quiz__options">
      <button
        v-for="(option, index) of hint.options"
        :key="option.text"
        class="quiz__option"
        :class="[compact ? 'text-body-13' : 'text-body-15', optionState(option) && `quiz__option--${optionState(option)}`, { 'quiz__option--done': resolved }]"
        :aria-disabled="resolved && !optionState(option)"
        @click.stop="choose(option)"
        @dblclick.stop
      >
        <span class="quiz__number" :class="compact ? 'text-micro-11' : 'text-caption-12'">{{ index + 1 }}</span>
        {{ option.text }}
      </button>
    </div>

    <div v-if="explanations.length" class="quiz__explanations">
      <p
        v-for="option of explanations"
        :key="option.text"
        class="quiz__explanation"
        :class="[compact ? 'text-caption-12' : 'text-body-13', option.isCorrect ? 'quiz__explanation--correct' : 'quiz__explanation--incorrect']"
      >
        <span class="quiz__mark">{{ option.isCorrect ? "✓" : "✕" }}</span>
        <span><b>{{ option.text }}</b> — {{ option.explanation }}</span>
      </p>
    </div>
  </div>
</template>

<style scoped>
.quiz {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.quiz--compact {
  gap: 10px;
}

.quiz__sentence {
  margin: 0;
  color: var(--color);
  user-select: text;
}
/* На карточке главный текст — перевод над упражнением, поэтому предложение с пропуском
   мельче и спокойнее по цвету. */
.quiz--compact .quiz__sentence {
  color: var(--text-secondary);
}

.quiz__blank {
  color: var(--text-tertiary);
}

.quiz__answer {
  color: var(--success-color);
}
/* На странице «Предложения» (макет 28.11.2026) цвет только у вариантов ответа: фраза серая,
   вставленный ответ — основным цветом с подчёркиванием, пояснения без серой подложки. */
.quiz:not(.quiz--compact) .quiz__sentence {
  color: var(--text-secondary);
}
.quiz:not(.quiz--compact) .quiz__answer {
  color: var(--color);
  text-decoration: underline;
  text-underline-offset: 4px;
}
.quiz:not(.quiz--compact) .quiz__explanations {
  padding: 0;
  background: none;
}

.quiz__options {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.quiz__option {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 6px;
  border: 1px solid var(--overlay-strong);
  background: var(--overlay-weak);
  color: var(--color);
  transition: background-color 0.13s ease-in-out, border-color 0.13s ease-in-out;
}
.quiz--compact .quiz__option {
  padding: 6px 10px;
}
.quiz__option:hover:not([aria-disabled="true"]):not(.quiz__option--done) {
  border-color: var(--accent-color-hover);
  background: var(--accent-color-tint);
}
/* Не атрибут disabled: отключённые кнопки не получают событий мыши, и карточка
   могла бы решить, что курсор с неё ушёл. */
.quiz__option[aria-disabled="true"] {
  opacity: 0.45;
  cursor: default;
}
.quiz__option--correct {
  border-color: var(--success-color);
  background: var(--success-tint);
}
.quiz__option--incorrect {
  border-color: var(--error-color);
  background: var(--error-tint);
}
.quiz__option--done {
  cursor: default;
}

.quiz__number {
  color: var(--text-tertiary);
}

.quiz__explanations {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 12px;
  border-radius: 8px;
  background: var(--overlay-weak);
}

.quiz__explanation {
  display: flex;
  gap: 8px;
  margin: 0;
  color: var(--text-secondary);
  user-select: text;
}
.quiz__explanation b {
  color: var(--color);
  font-weight: 600;
}

.quiz__mark {
  flex-shrink: 0;
  font-weight: 700;
}
.quiz__explanation--correct .quiz__mark {
  color: var(--success-color);
}
.quiz__explanation--incorrect .quiz__mark {
  color: var(--error-color);
}
</style>
