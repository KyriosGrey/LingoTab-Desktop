// Общее состояние «перевод получить не удалось» для плашки в главном окне.
// Перенесено из расширения (useTranslateFailureNotice.ts).
import { ref } from "vue";
import { isQuotaExhausted } from "./myMemoryTranslation";

// "quota" — запасной переводчик раздал бесплатные переводы на сегодня и завтра заработает снова:
// штатное, само проходящее состояние, о нём говорится спокойнее.
// "unavailable" — не удалось достучаться ни до одного сервиса.
export type TranslateFailureReason = "quota" | "unavailable";

// Закрытая плашка молчит полчаса: иначе она возвращалась бы на каждом следующем слове,
// пока перевод недоступен. Это не отключение навсегда: позже о новой неудаче сообщат снова.
const DISMISS_COOLDOWN_MS = 30 * 60 * 1000;

export const hasFailure = ref(false);
export const failureReason = ref<TranslateFailureReason>("unavailable");
let dismissedUntil = 0;

// Почему только что не удался перевод.
export function currentFailureReason(): TranslateFailureReason {
  return isQuotaExhausted() ? "quota" : "unavailable";
}

// Вызывается, только когда не сработал ни один источник перевода. Если один из запасных
// ответил, сообщать не о чем: перевод на экране.
export function reportFailure(reason: TranslateFailureReason) {
  if (Date.now() < dismissedUntil) return;
  failureReason.value = reason;
  hasFailure.value = true;
}

export function dismissFailure() {
  dismissedUntil = Date.now() + DISMISS_COOLDOWN_MS;
  hasFailure.value = false;
}
