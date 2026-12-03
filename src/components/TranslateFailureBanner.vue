<script setup lang="ts">
// Плашка «перевод недоступен» с причиной. Перенесена из расширения (GoogleTranslateErrorBanner.vue).
// Показывается, только когда не сработал ни один источник перевода.
import { t } from "../i18n";
import { dismissFailure, failureReason, hasFailure } from "../translate/failureNotice";
</script>

<template>
  <div v-if="hasFailure" class="banner">
    <span class="banner__label text-body-13-strong">
      {{ failureReason === "quota" ? t("failure.quotaLabel") : t("common.translationUnavailable") }}
    </span>
    <span class="banner__divider" />
    <p class="banner__text text-body-13">
      {{ failureReason === "quota" ? t("failure.quotaMessage") : t("failure.unavailableMessage") }}
    </p>
    <button type="button" class="banner__close" data-tip-pos="bottom" data-tip-align="end" :data-tip="t('card.close')" :aria-label="t('card.close')" @click="dismissFailure">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
      </svg>
    </button>
  </div>
</template>

<style scoped>
/* Цвет тревоги один и тот же в светлой и тёмной теме, как и --error-color:
   плашка должна выделяться, а не сливаться с окном. */
.banner {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  flex-shrink: 0;
  padding: 10px 32px;
  background: var(--banner-error-bg);
  border-bottom: 1px solid var(--error-border);
}

.banner__label {
  flex-shrink: 0;
  padding-top: 1px;
  color: var(--error-color);
  white-space: nowrap;
}

.banner__divider {
  flex-shrink: 0;
  align-self: stretch;
  width: 1px;
  background: var(--error-border);
}

.banner__text {
  flex: 1;
  margin: 0;
  color: var(--banner-error-text);
}

.banner__close {
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--error-color);
  transition: background-color 0.15s ease;
}
.banner__close:hover {
  background: var(--error-tint);
}
.banner__close svg {
  width: 18px;
  height: 18px;
}
</style>
