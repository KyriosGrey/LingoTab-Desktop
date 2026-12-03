<script setup lang="ts">
import { ref } from "vue";
import ActionButton from "./components/ActionButton.vue";
import Checkbox from "./components/Checkbox.vue";
import Section from "./components/Section.vue";
import SettingsGroup from "./components/SettingsGroup.vue";
import { t } from "./i18n";
import {
  buildAiPrompt,
  deleteUserList,
  openListsFolder,
  parseWordsFile,
  saveUserList,
  type UserList,
} from "./userLists";

const props = defineProps<{
  lists: UserList[]
  selected: string[]
  // Последний выбранный список (среди встроенных и своих) нельзя снять.
  lockLastSelected: boolean
  targetLanguageName: string
}>();

const emit = defineEmits<{
  "update:selected": [value: string[]]
  // Файлы в папке изменились — списки нужно перечитать.
  "changed": []
  // Файл не удалось записать или удалить в папке программы.
  "saveFailed": []
}>();

// Список слов столько не весит; ограничение не даёт загрузить в память случайный огромный файл.
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const MAX_WORDS = 20000;

const fileInput = ref<HTMLInputElement>();
const importMessage = ref<{ text: string, isError: boolean }>();
// Подсказка, что делать со скопированным запросом; остаётся, пока страница открыта.
const isPromptCopied = ref(false);
// Имя файла, удаление которого ждёт подтверждения вторым кликом.
const pendingDelete = ref<string>();

function toggle(fileName: string, isSelected: boolean) {
  emit("update:selected", isSelected
    ? [...props.selected, fileName]
    : props.selected.filter((item) => item !== fileName));
}

async function onFileChosen(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  // Сбрасываем поле, чтобы тот же файл можно было выбрать повторно.
  input.value = "";
  if (!file) return;

  if (file.size > MAX_FILE_BYTES) {
    importMessage.value = { text: t("import.tooBig"), isError: true };
    return;
  }

  let parsed: ReturnType<typeof parseWordsFile>;
  try {
    parsed = parseWordsFile(await file.text());
    if (!parsed.words.length)
      throw new Error("Empty list");
  }
  catch {
    importMessage.value = { text: t("userLists.readError"), isError: true };
    return;
  }

  const { name, words, skipped } = parsed;
  if (words.length > MAX_WORDS) {
    importMessage.value = { text: t("userLists.tooManyWords", { max: MAX_WORDS }), isError: true };
    return;
  }

  try {
    const baseName = file.name.replace(/\.[^.]+$/, "");
    const fileName = `${baseName}.json`;
    await saveUserList(fileName, name || baseName, words);

    if (!props.selected.includes(fileName))
      emit("update:selected", [...props.selected, fileName]);
    emit("changed");
    importMessage.value = {
      text: skipped
        ? `${t("userLists.imported", { count: words.length })} ${t("userLists.skipped", { count: skipped })}`
        : t("userLists.imported", { count: words.length }),
      isError: false,
    };
  }
  catch {
    importMessage.value = undefined;
    emit("saveFailed");
  }
}

async function onDelete(fileName: string) {
  if (pendingDelete.value !== fileName) {
    pendingDelete.value = fileName;
    return;
  }
  pendingDelete.value = undefined;
  try {
    await deleteUserList(fileName);
  }
  catch {
    emit("saveFailed");
    return;
  }
  if (props.selected.includes(fileName))
    emit("update:selected", props.selected.filter((item) => item !== fileName));
  emit("changed");
}

async function copyPrompt() {
  await navigator.clipboard.writeText(buildAiPrompt(props.targetLanguageName));
  isPromptCopied.value = true;
}
</script>

<template>
  <SettingsGroup
    :title="t('userLists.title')"
    :description="t('userLists.description')"
  >
    <Section
      :title="t('userLists.addTitle')"
      :description="t('userLists.addDescription')"
    >
      <template #bar>
        <div class="user-lists__actions">
          <ActionButton @click="fileInput?.click()">
            {{ t("userLists.importFile") }}
          </ActionButton>
          <ActionButton @click="openListsFolder">
            {{ t("action.openFolder") }}
          </ActionButton>
        </div>
        <input ref="fileInput" class="user-lists__file-input" type="file" accept=".json,application/json" @change="onFileChosen">
      </template>

      <p
        v-if="importMessage"
        class="user-lists__message text-body-13"
        :class="{ 'user-lists__message--error': importMessage.isError }"
      >
        {{ importMessage.text }}
      </p>
    </Section>

    <Section
      :title="t('userLists.promptTitle')"
      :description="t('userLists.promptDescription')"
    >
      <template #bar>
        <div class="user-lists__actions">
          <ActionButton @click="copyPrompt">
            {{ t("userLists.copyPrompt") }}
          </ActionButton>
        </div>
      </template>

      <p v-if="isPromptCopied" class="user-lists__message text-body-13">{{ t("userLists.copied") }}</p>
    </Section>

    <Section
      :title="t('userLists.mineTitle')"
      :description="t('userLists.mineDescription')"
    >
      <div v-if="lists.length" class="user-lists__rows">
        <div v-for="list of lists" :key="list.fileName" class="user-lists__row">
          <Checkbox
            v-if="!list.broken"
            :model-value="selected.includes(list.fileName)"
            :disabled="lockLastSelected && selected.includes(list.fileName)"
            @update:model-value="toggle(list.fileName, $event)"
          >
            <span class="text-body-16">{{ list.name }}</span>
            <span class="user-lists__count text-body-13-italic">{{ list.words.length }}</span>
          </Checkbox>
          <span v-else class="user-lists__broken text-body-13">
            {{ t("userLists.unreadable", { file: list.fileName }) }}
          </span>

          <button
            class="user-lists__delete text-body-13"
            :class="{ 'user-lists__delete--confirm': pendingDelete === list.fileName }"
            @click="onDelete(list.fileName)"
            @blur="pendingDelete = undefined"
          >
            {{ pendingDelete === list.fileName ? t("userLists.deleteConfirm") : t("userLists.delete") }}
          </button>
        </div>
      </div>
      <p v-else class="user-lists__empty text-body-13">
        {{ t("userLists.empty") }}
      </p>
    </Section>
  </SettingsGroup>
</template>

<style scoped>
.user-lists__actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.user-lists__file-input {
  display: none;
}

.user-lists__message,
.user-lists__empty {
  margin: 0;
  color: var(--success-color);
}
.user-lists__message--error {
  color: var(--error-color);
}
.user-lists__empty {
  color: var(--text-secondary);
}

.user-lists__rows {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.user-lists__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.user-lists__count {
  color: var(--text-secondary);
}

.user-lists__broken {
  color: var(--error-color);
}

.user-lists__delete {
  flex-shrink: 0;
  padding: 0;
  border: none;
  background: none;
  color: var(--text-tertiary);
  transition: color 0.13s ease-in-out;
}
.user-lists__delete:hover,
.user-lists__delete--confirm {
  color: var(--error-color);
}
</style>
