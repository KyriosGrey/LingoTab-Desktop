<script setup lang="ts">
// Окно правки слова из расширения (shared/EditWordModal.vue): слово, свой перевод
// и свои примеры. С пустым editedWord работает как «Добавить слово».
import { computed, ref, watch } from "vue";
import Modal from "./components/Modal.vue";
import type { IWordExample } from "./examples/wordExamples";
import { t } from "./i18n";
import { setWordMark, type WordMarks } from "./marks";
import { getCachedTranslation, guessSourceLanguage, translate } from "./translate/translateText";
import {
  EXAMPLE_MAX_LENGTH,
  EXAMPLES_MAX_COUNT,
  findOwnTranslation,
  setOwnExamples,
  setOwnTranslation,
  TRANSLATION_MAX_LENGTH,
  WORD_MAX_LENGTH,
  type OwnExamples,
  type OwnTranslations,
  type UserList,
} from "./userLists";

const props = defineProps<{
  modelValue: boolean
  // Пустая строка — режим «Добавить слово».
  editedWord: string
  marks: WordMarks
  userLists: UserList[]
  ownTranslations: OwnTranslations
  ownExamples: OwnExamples
  translationLanguage: string
}>();

const emit = defineEmits<{
  "update:modelValue": [value: boolean]
  // Слово сохранено. oldWord отличается от word, если слово переименовали.
  "saved": [word: string, oldWord: string]
  // Запись в папку программы не удалась.
  "saveFailed": []
}>();

const isOpen = computed({
  get: () => props.modelValue,
  set: (value: boolean) => emit("update:modelValue", value),
});
const isAddMode = computed(() => !props.editedWord);

const word = ref("");
const translation = ref("");
// Свои примеры использования; пустые отбрасываются при сохранении.
const examples = ref<IWordExample[]>([]);
// Перевод из сети, которым поле было заполнено заранее. Если сохранить его нетронутым,
// он не должен превратиться в «ваш» перевод.
let prefilledApiTranslation = "";

const isTranslating = ref(false);
const translateError = ref(false);
const isSaving = ref(false);

watch(() => props.modelValue, async (open) => {
  if (!open) return;

  const edited = props.editedWord;
  word.value = edited;
  examples.value = (props.ownExamples[edited.toLowerCase()] ?? []).map((example) => ({ ...example }));
  isTranslating.value = false;
  translateError.value = false;
  isSaving.value = false;

  const own = edited ? findOwnTranslation(edited, props.userLists, props.ownTranslations) : undefined;
  prefilledApiTranslation = "";
  translation.value = own ?? "";
  if (own || !edited) return;

  // Своего перевода нет — подставляем сохранённый перевод из сети, если он есть.
  const cached = await getCachedTranslation(edited, props.translationLanguage, guessSourceLanguage(edited));
  // Пока шёл запрос, окно могли закрыть или начать печатать.
  if (!props.modelValue || props.editedWord !== edited || translation.value) return;
  prefilledApiTranslation = cached ?? "";
  translation.value = prefilledApiTranslation;
});

watch([word, translation], () => {
  translateError.value = false;
});

const normalizedWord = computed(() => word.value.trim().toLowerCase());

const wordError = computed(() => {
  const w = normalizedWord.value;
  if (!w) return "";
  if (w !== props.editedWord.toLowerCase() && props.marks.learning.includes(w))
    return t("editWord.duplicateWord");
  return "";
});

// Не ошибка: слово из «Выучил» или «Скрытых» при сохранении просто переносится в «Изучаю».
const wordHint = computed(() => {
  const w = normalizedWord.value;
  if (!w || wordError.value) return "";
  if (props.marks.learned.includes(w)) return t("editWord.movedFromLearned");
  if (props.marks.ignored.includes(w)) return t("editWord.movedFromIgnored");
  return "";
});

const isFormValid = computed(() => Boolean(normalizedWord.value) && !wordError.value);

async function handleTranslate() {
  if (!isFormValid.value || isTranslating.value) return;

  const w = normalizedWord.value;
  isTranslating.value = true;
  let result = "";
  try {
    result = await translate(w, props.translationLanguage, undefined, guessSourceLanguage(w));
  }
  catch {
    // Ни один переводчик не ответил — сообщение под полем.
  }
  isTranslating.value = false;

  if (!result) {
    translateError.value = true;
    return;
  }

  // Перевод запрошен явно, поэтому при сохранении он считается своим.
  prefilledApiTranslation = "";
  translation.value = result.slice(0, TRANSLATION_MAX_LENGTH);
}

function addExample() {
  if (examples.value.length < EXAMPLES_MAX_COUNT)
    examples.value.push({ text: "", translation: "" });
}

function removeExample(index: number) {
  examples.value.splice(index, 1);
}

async function handleSubmit() {
  if (!isFormValid.value || isSaving.value) return;

  const oldWord = props.editedWord.toLowerCase();
  const newWord = normalizedWord.value;
  isSaving.value = true;

  try {
    // Слово переименовали: старое убирается из «Изучаю» вместе со своим переводом и примерами.
    if (oldWord && newWord !== oldWord) {
      await setWordMark(oldWord, "none");
      await setOwnTranslation(oldWord, "");
      await setOwnExamples(oldWord, []);
    }

    // Как в расширении: сохранённое слово всегда оказывается в «Изучаю».
    await setWordMark(newWord, "learning");
    const isUntouchedApiTranslation = prefilledApiTranslation && translation.value.trim() === prefilledApiTranslation;
    await setOwnTranslation(newWord, isUntouchedApiTranslation ? "" : translation.value);
    await setOwnExamples(newWord, examples.value);
  }
  catch {
    isSaving.value = false;
    emit("saveFailed");
    return;
  }

  emit("saved", newWord, oldWord);
  isOpen.value = false;
}
</script>

<template>
  <Modal
    v-model="isOpen"
    :title="isAddMode ? t('editWord.addTitle') : t('editWord.title')"
    max-width="420px"
  >
    <form class="form" @submit.prevent="handleSubmit">
      <label class="form__label text-body-13">
        {{ t("editWord.word") }}
        <input
          v-model="word"
          class="form__input text-body-16"
          :class="{ 'form__input--error': wordError }"
          :maxlength="WORD_MAX_LENGTH"
        >
        <small v-if="wordError" class="form__error text-body-13-italic">
          {{ wordError }}
        </small>
        <small v-else-if="wordHint" class="form__hint text-body-13-italic">
          {{ wordHint }}
        </small>
      </label>

      <div class="form__label text-body-13">
        <span class="form__label-row">
          <label for="edit-word-translation">{{ t("editWord.translation") }}</label>
          <span class="form__counter">{{ translation.length }}/{{ TRANSLATION_MAX_LENGTH }}</span>
        </span>
        <div class="form__textarea-wrap">
          <textarea
            id="edit-word-translation"
            v-model="translation"
            class="form__input form__textarea text-body-16"
            rows="2"
            :maxlength="TRANSLATION_MAX_LENGTH"
            :placeholder="t('editWord.translationPlaceholder')"
            @keydown.enter.prevent="handleSubmit"
          />
          <button
            type="button"
            class="form__translate-btn"
            :class="{ 'form__translate-btn--loading': isTranslating }"
            :data-tip="t('editWord.translate')"
            :aria-label="t('editWord.translate')"
            :disabled="!isFormValid || isTranslating"
            @click="handleTranslate"
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M12.87 15.07l-2.54-2.51l.03-.03A17.5 17.5 0 0 0 14.07 6H17V4h-7V2H8v2H1v1.99h11.17C11.5 7.92 10.44 9.75 9 11.35C8.07 10.32 7.3 9.19 6.69 8h-2c.73 1.63 1.73 3.17 2.98 4.56l-5.09 5.02L4 19l5-5l3.11 3.11zM18.5 10h-2L12 22h2l1.12-3h4.75L21 22h2zm-2.62 7l1.62-4.33L19.12 17z" />
            </svg>
          </button>
        </div>
        <small v-if="translateError" class="form__error text-body-13-italic">
          {{ t("editWord.translateFailed") }}
        </small>
      </div>

      <div class="form__label text-body-13">
        <span class="form__label-row">
          <span>{{ t("editWord.examples") }}</span>
          <span class="form__counter">{{ examples.length }}/{{ EXAMPLES_MAX_COUNT }}</span>
        </span>
        <div v-if="examples.length" class="form__examples tiny-scrollbar">
          <div v-for="(example, index) of examples" :key="index" class="form__example">
            <div class="form__example-fields">
              <input
                v-model="example.text"
                class="form__example-input text-body-16"
                :maxlength="EXAMPLE_MAX_LENGTH"
                :placeholder="t('editWord.examplePlaceholder')"
              >
              <input
                v-model="example.translation"
                class="form__example-input text-body-16"
                :maxlength="EXAMPLE_MAX_LENGTH"
                :placeholder="t('editWord.exampleTranslationPlaceholder')"
              >
            </div>
            <button
              type="button"
              class="form__remove-example-btn"
              data-tip-pos="left"
              :data-tip="t('editWord.removeExample')"
              :aria-label="t('editWord.removeExample')"
              @click="removeExample(index)"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
              </svg>
            </button>
          </div>
        </div>
        <button
          v-if="examples.length < EXAMPLES_MAX_COUNT"
          type="button"
          class="form__add-example-btn text-body-13"
          @click="addExample"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path fill="currentColor" d="M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6z" />
          </svg>
          {{ t("editWord.addExample") }}
        </button>
      </div>

      <div class="form__footer">
        <button type="button" class="form__cancel-btn text-body-13" @click="isOpen = false">
          {{ t("editWord.cancel") }}
        </button>
        <button type="submit" class="form__submit-btn text-body-13" :disabled="!isFormValid || isSaving">
          {{ t("editWord.done") }}
        </button>
      </div>
    </form>
  </Modal>
</template>

<style scoped>
/* Стили формы перенесены из расширения (EditWordModal.vue). */
.form {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.form__label {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  color: var(--text-secondary);
}
.form__label-row {
  display: flex;
  justify-content: space-between;
}
.form__counter {
  font-variant-numeric: tabular-nums;
}
.form__input {
  background-color: var(--bg-color);
  color: var(--color);
  border: 1px solid var(--overlay-weak);
  outline: none;
  height: 34px;
  border-radius: 6px;
  padding: 8px 10px;
  user-select: text;
  transition: border-color 0.15s ease-in-out;
}
.form__textarea {
  width: 100%;
  height: auto;
  resize: none;
  font-family: inherit;
  /* место под кнопку перевода в углу */
  padding-right: 40px;
}
.form__textarea-wrap {
  position: relative;
  display: flex;
}
.form__translate-btn {
  position: absolute;
  top: 4px;
  right: 4px;
  display: inline-flex;
  padding: 5px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--text-secondary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.form__translate-btn svg,
.form__remove-example-btn svg {
  width: 18px;
  height: 18px;
}
.form__translate-btn:hover:not(:disabled) {
  background-color: var(--overlay-weak);
  color: var(--accent-color-hover);
}
.form__translate-btn:disabled {
  cursor: not-allowed;
  opacity: 0.4;
}
.form__translate-btn--loading:disabled {
  cursor: progress;
  opacity: 1;
  color: var(--accent-color-hover);
  animation: translate-pulse 0.9s ease-in-out infinite alternate;
}
@keyframes translate-pulse {
  from { opacity: 1; }
  to { opacity: 0.35; }
}
.form__hint {
  color: var(--text-secondary);
}
.form__input:focus {
  border-color: var(--accent-color-hover);
}
.form__input--error,
.form__input--error:focus {
  border-color: var(--error-color);
}
.form__error {
  color: var(--error-color);
}

/* Каждый пример: поля предложения и перевода в одной рамке, крестик справа.
   Список прокручивается сам, потому что само окно не прокручивается. */
.form__examples {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 40vh;
  overflow-y: auto;
}
.form__example {
  display: flex;
  align-items: center;
  gap: 4px;
}
.form__example-fields {
  flex: 1;
  display: flex;
  flex-direction: column;
  border: 1px solid var(--overlay-weak);
  border-radius: 6px;
  background-color: var(--bg-color);
  transition: border-color 0.15s ease-in-out;
}
.form__example-fields:focus-within {
  border-color: var(--accent-color-hover);
}
.form__example-input {
  height: 34px;
  padding: 8px 10px;
  border: none;
  outline: none;
  background: transparent;
  color: var(--color);
  font-family: inherit;
  user-select: text;
}
.form__example-input + .form__example-input {
  border-top: 1px solid var(--overlay-weak);
}
.form__remove-example-btn {
  display: inline-flex;
  padding: 5px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--text-secondary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.form__remove-example-btn:hover {
  background-color: var(--overlay-weak);
  color: var(--color);
}
.form__add-example-btn {
  display: inline-flex;
  align-items: center;
  align-self: flex-start;
  gap: 4px;
  padding: 4px 6px;
  margin-left: -6px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--accent-color-hover);
  font-family: inherit;
  transition: background-color 0.13s ease-in-out;
}
.form__add-example-btn svg {
  width: 16px;
  height: 16px;
}
.form__add-example-btn:hover {
  background-color: var(--overlay-weak);
}

.form__footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.form__footer button {
  border-radius: 4px;
  font-family: inherit;
}

.form__cancel-btn {
  padding: 8px 12px;
  border: 1px solid var(--overlay-strong);
  background-color: var(--overlay-weak);
  color: var(--color);
}
.form__cancel-btn:hover {
  background-color: var(--overlay-strong);
}

.form__submit-btn {
  padding: 8px 16px;
  height: 34px;
  border: 1px solid var(--overlay-strong);
  background-color: var(--accent-color-hover);
  color: var(--on-accent-color);
  transition: filter 0.15s ease-in-out;
}
.form__submit-btn:hover:not(:disabled) {
  filter: brightness(1.1);
}
.form__submit-btn:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}
</style>
