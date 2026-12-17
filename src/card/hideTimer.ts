// Отсчёт до исчезновения карточки. Пока он идёт, сверху карточки бежит полоска времени.
import { ref } from "vue";

export function useHideTimer(onTimeout: () => void) {
  // Длительность текущего отсчёта до исчезновения; 0 — отсчёт остановлен (курсор на карточке).
  const countdownMs = ref(0);
  // Меняется при каждом новом отсчёте, чтобы полоска времени начинала анимацию заново.
  const countdownKey = ref(0);
  let hideTimer: number | undefined;

  function startHideTimer(ms: number) {
    window.clearTimeout(hideTimer);
    hideTimer = window.setTimeout(onTimeout, ms);
    countdownMs.value = ms;
    countdownKey.value++;
  }

  function stopHideTimer() {
    window.clearTimeout(hideTimer);
    countdownMs.value = 0;
  }

  return { countdownMs, countdownKey, startHideTimer, stopHideTimer };
}
