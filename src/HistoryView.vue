<script setup lang="ts">
// Страница «Недавние слова»: последние слова, показанные карточкой или открытые в окне.
import { ref, watch } from "vue";
import { t } from "./i18n";
import { getCachedTranslations } from "./translate/translateText";
import { findOwnTranslation, type OwnTranslations, type UserList } from "./userLists";

const props = defineProps<{
  history: string[]
  userLists: UserList[]
  ownTranslations: OwnTranslations
  translationLanguage: string
}>();

defineEmits<{
  select: [word: string]
}>();

// Переводы под словами берутся только с диска, сеть ради списка не запрашивается.
const cachedTranslations = ref<Record<string, string>>({});

watch(
  [() => props.history, () => props.translationLanguage],
  async ([list, language]) => {
    cachedTranslations.value = await getCachedTranslations(list, language);
  },
  { immediate: true },
);

function translationOf(word: string) {
  return findOwnTranslation(word, props.userLists, props.ownTranslations) ?? cachedTranslations.value[word];
}
</script>

<template>
  <div class="history">
    <p class="history__hint text-body-13">
      {{ t("history.hint") }}
    </p>

    <ul v-if="history.length" class="history__list">
      <li v-for="item of history" :key="item" class="history__row" @click="$emit('select', item)">
        <span class="history__word text-body-16">{{ item }}</span>
        <span v-if="translationOf(item)" class="history__translation text-body-13">{{ translationOf(item) }}</span>
      </li>
    </ul>
    <p v-else class="history__hint text-body-13">{{ t("history.empty") }}</p>
  </div>
</template>

<style scoped>
.history {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.history__hint {
  margin: 0;
  color: var(--text-secondary);
}

/* Строки те же, что в списках «Мои слова». */
.history__list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.history__row {
  display: flex;
  flex-direction: column;
  padding: 8px;
  border-radius: 4px;
  cursor: pointer;
}
.history__row:hover {
  background-color: var(--overlay-weak);
}

.history__word {
  color: var(--color);
  text-transform: capitalize;
}

.history__translation {
  color: var(--text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
