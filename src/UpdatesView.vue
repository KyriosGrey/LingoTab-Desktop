<script setup lang="ts">
// Страница «История обновлений»: что появилось в каждой версии программы.
import { openUrl } from "@tauri-apps/plugin-opener";
import PATCH_NOTES from "./data/patchNotes";
import { t, uiLanguage } from "./i18n";
import ActionButton from "./components/ActionButton.vue";
import Icon from "./components/Icon.vue";

// Кнопка открывает страницу релизов репозитория программы (с 03.12.2026 — свой репозиторий).
// Настоящая проверка (состояния «Проверяем…», «Последняя версия», «Скачать», ошибка —
// в макете Figma) пока не сделана: кнопка просто ведёт на страницу, где лежат новые версии.
const RELEASES_URL = "https://github.com/KyriosGrey/LingoTab-Desktop/releases";

// Месяц и год выпуска на языке интерфейса: "2026-11" -> "ноябрь 2026 г." / "November 2026".
function formatDate(date: string) {
  const [year, month] = date.split("-").map(Number);
  return new Intl.DateTimeFormat(uiLanguage.value, { month: "long", year: "numeric" })
    .format(new Date(year, month - 1, 1));
}
</script>

<template>
  <div class="updates">
    <div class="updates__about">
      <p class="updates__info text-body-13">
        LingoTab {{ PATCH_NOTES[0].version }} | MIT License<br />
        Copyright © 2025-PRESENT Serhii Syvorotkin
      </p>
      <ActionButton @click="openUrl(RELEASES_URL)">
        <Icon name="refresh" />
        {{ t("updates.check") }}
      </ActionButton>
    </div>
    <section v-for="note of PATCH_NOTES" :key="note.version" class="updates__note">
      <header class="updates__header">
        <h2 class="updates__version text-heading-18">{{ t("nav.version", { version: note.version }) }}</h2>
        <span class="updates__date text-body-13">{{ formatDate(note.date) }}</span>
      </header>
      <p v-if="note.intro" class="updates__intro text-body-13">{{ note.intro[uiLanguage] ?? note.intro.en }}</p>
      <div class="updates__new">
        <h3 class="updates__subtitle text-body-16">{{ t("updates.new") }}</h3>
        <ul class="updates__changes">
          <li v-for="change of (note.changes[uiLanguage] ?? note.changes.en)" :key="change" class="text-body-13">
            {{ change }}
          </li>
        </ul>
      </div>
    </section>
  </div>
</template>

<style scoped>
.updates {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

/* Блок версии над карточками (макет 28.11.2026): без рамки, копирайт как в расширении. */
.updates__about {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.updates__info {
  margin: 0;
  color: var(--text-tertiary);
  user-select: text;
}

.updates__note {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 24px;
  border-radius: 8px;
  background: var(--card-bg);
  border: 1px solid var(--overlay-strong);
}

.updates__header {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
}

.updates__version {
  margin: 0;
}

.updates__date {
  color: var(--text-tertiary);
}

.updates__intro {
  margin: 0;
  color: var(--text-secondary);
}

/* Карточек обновлений со временем станет много, поэтому текст мелкий и плотный (макет 28.11.2026). */
.updates__new {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.updates__subtitle {
  margin: 0;
  color: var(--color);
}

.updates__changes {
  margin: 0;
  padding-left: 20px;
  color: var(--text-secondary);
}
</style>
