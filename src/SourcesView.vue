<script setup lang="ts">
// Страница «Источники слов»: из каких списков карточка берёт слова.
// Встроенные списки, свои списки в файлах и режим «Только изучаемые слова».
import { computed } from "vue";
import Checkbox from "./components/Checkbox.vue";
import Section from "./components/Section.vue";
import SettingsGroup from "./components/SettingsGroup.vue";
import Toggle from "./components/Toggle.vue";
import LANGUAGES from "./data/googleTranslateLanguages";
import { t } from "./i18n";
import type { Settings } from "./settings";
import type { UserList } from "./userLists";
import UserLists from "./UserLists.vue";
import { WORD_LISTS } from "./words";

const props = defineProps<{
  settings: Settings
  userLists: UserList[]
  // Сколько слов сейчас в списке «Изучаю»: от этого зависит, работает ли режим «Только изучаемые».
  learningCount: number
}>();

const emit = defineEmits<{
  update: [key: keyof Settings, value: Settings[keyof Settings]]
  // Файлы своих списков изменились — их нужно перечитать.
  listsChanged: []
  saveFailed: []
}>();

const WORD_LIST_ENTRIES = Object.entries(WORD_LISTS).map(([key, { name, list }]) => ({
  key,
  name,
  count: list.length,
}));

// Сколько списков выбрано всего: последний оставшийся снять нельзя, иначе карточке нечего показывать.
const selectedCount = computed(() => {
  const existing = props.userLists.map((list) => list.fileName);
  return props.settings.selectedWordLists.length
    + props.settings.selectedUserLists.filter((fileName) => existing.includes(fileName)).length;
});

const targetLanguageName = computed(() =>
  LANGUAGES.find(({ code }) => code === props.settings.translationLanguage)?.lang ?? "Russian");

function toggleWordList(key: string, selected: boolean) {
  const current = props.settings.selectedWordLists;
  emit("update", "selectedWordLists", selected ? [...current, key] : current.filter((item) => item !== key));
}
</script>

<template>
  <div class="page">
    <SettingsGroup data-section="mode" :title="t('sub.mode')">
      <Section
        :title="t('sources.learningOnly')"
        :description="learningCount ? t('sources.learningOnlyOn') : t('sources.learningOnlyEmpty')"
      >
        <template #bar>
          <Toggle
            :model-value="settings.learningOnly"
            @update:model-value="emit('update', 'learningOnly', $event)"
          />
        </template>
      </Section>
    </SettingsGroup>

    <SettingsGroup data-section="builtin" :title="t('sub.builtin')" :description="t('sources.builtinDescription')">
      <div class="page__lists">
        <Checkbox
          v-for="list of WORD_LIST_ENTRIES"
          :key="list.key"
          :model-value="settings.selectedWordLists.includes(list.key)"
          :disabled="selectedCount === 1 && settings.selectedWordLists.includes(list.key)"
          @update:model-value="toggleWordList(list.key, $event)"
        >
          <span class="text-body-16">{{ list.name }}</span>
          <span class="page__list-count text-body-13-italic">{{ list.count }}</span>
        </Checkbox>
      </div>
    </SettingsGroup>

    <UserLists
      data-section="own"
      :lists="userLists"
      :selected="settings.selectedUserLists"
      :lock-last-selected="selectedCount === 1"
      :target-language-name="targetLanguageName"
      @update:selected="emit('update', 'selectedUserLists', $event)"
      @changed="emit('listsChanged')"
      @save-failed="emit('saveFailed')"
    />
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 32px;
}

.page__lists {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px 24px;
}

.page__list-count {
  color: var(--text-secondary);
}
</style>
