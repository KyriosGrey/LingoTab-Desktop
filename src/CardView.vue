<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import PrimaryButton from "./components/PrimaryButton.vue";
import SentenceQuiz from "./components/SentenceQuiz.vue";
import Skeleton from "./components/Skeleton.vue";
import { getWordMarks, setWordMark, type WordMark, type WordMarks } from "./marks";
import { t } from "./i18n";
import { hasOptions, nextSentenceForCard, type HintData, type Sentence } from "./sentences/packs";
import { getSettings, type Settings } from "./settings";
import { currentFailureReason, type TranslateFailureReason } from "./translate/failureNotice";
import { translateWord } from "./translate/translateText";
import { findOwnTranslation, loadOwnTranslations, loadUserLists, type OwnTranslations, type UserList } from "./userLists";
import { addToHistory, pickRandomWord } from "./words";

const FADE_MS = 200;
// Сетевой перевод запрашивается, только если слово продержалось на карточке столько времени.
// Быстрое листание кнопкой «Дальше» не превращается в поток запросов к переводчикам.
const TRANSLATE_DELAY_MS = 350;

function randomSpoilerMode(): "translation" | "word" {
  return Math.random() < 0.5 ? "translation" : "word";
}

// Пустая строка — показывать нечего: все слова из выбранных списков скрыты.
const word = ref("");
// Перевод подгружается после появления карточки: undefined — ещё грузится.
const translation = ref<string>();
const translationFailed = ref(false);
// Почему перевода нет: от этого зависит текст на карточке.
const failureReason = ref<TranslateFailureReason>("unavailable");
// Как в расширении: случайно прячется либо слово, либо перевод.
const spoilerMode = ref(randomSpoilerMode());
// Карточка показывает слово из списка «Выучил» — повторение, а не новое слово.
const isRepetition = ref(false);
// Карточка показывает предложение из набора вместо слова.
const sentence = ref<Sentence>();
const sentenceRevealed = ref(false);
// Вид первой карточки решило ядро при создании окна.
const initialKind = new URLSearchParams(window.location.search).get("kind") ?? "word";
// Высота окна, которую карточка сообщила ядру последней; undefined — обычная высота карточки-слова.
let reportedHeight: number | undefined;
const cardEl = ref<HTMLElement>();
// Карточка-предложение следит за высотой своего содержимого и подгоняет под неё окно.
const resizeObserver = new ResizeObserver(() => fitToContent());
// Номер последнего запрошенного слова: защищает от наложения при быстром «Дальше».
let showSequence = 0;

const settings = ref<Settings>();
let userLists: UserList[] = [];
let ownTranslations: OwnTranslations = {};
const marks = ref<WordMarks>({ learning: [], learned: [], ignored: [] });
const revealed = ref(false);
const leaving = ref(false);
// Длительность текущего отсчёта до исчезновения; 0 — отсчёт остановлен (курсор на карточке).
const countdownMs = ref(0);
// Меняется при каждом новом отсчёте, чтобы полоска времени начинала анимацию заново.
const countdownKey = ref(0);
let hideTimer: number | undefined;
let translateTimer: number | undefined;
let translateAbort: AbortController | undefined;

function closeCard() {
  leaving.value = true;
  window.setTimeout(() => getCurrentWindow().close(), FADE_MS);
}

function startHideTimer(ms: number) {
  window.clearTimeout(hideTimer);
  hideTimer = window.setTimeout(closeCard, ms);
  countdownMs.value = ms;
  countdownKey.value++;
}

function stopHideTimer() {
  window.clearTimeout(hideTimer);
  countdownMs.value = 0;
}

// Сколько карточка висит сама: у предложения своё время, на нём больше текста.
function visibleMs() {
  if (!settings.value) return 0;
  return (sentence.value ? settings.value.sentenceVisibleSeconds : settings.value.cardVisibleSeconds) * 1000;
}

function onMouseLeave() {
  if (!settings.value || swiping.value) return;
  const fullMs = visibleMs();
  const giveTimeToRead = revealed.value && settings.value.restartTimerAfterReveal;
  startHideTimer(giveTimeToRead ? fullMs : settings.value.hideAfterLeaveMs);
}

// Окно карточки-предложения повторяет высоту содержимого: короткое предложение — низкая
// карточка, появилось пояснение к ответу — карточка выросла. Карточка-слово всегда одной высоты.
function fitToContent() {
  // 24 — поля вокруг карточки внутри окна (по 12 пикселей сверху и снизу), в них тень.
  // Окно повторяет высоту любой карточки: у слова, повторения и предложения она разная.
  const height = cardEl.value ? Math.ceil(cardEl.value.offsetHeight) + 24 : undefined;
  if (height === reportedHeight) return;
  reportedHeight = height;
  invoke("set_card_layout", { height: height ?? null });
}

// Меняет высоту окна, если карточка переходит от слова к предложению или обратно.
async function useLayout() {
  await nextTick();
  if (cardEl.value) resizeObserver.observe(cardEl.value);
  fitToContent();
}

// Полоса сверху — только у особых карточек: повторения и предложения. Обычное слово без неё.
const bandLabel = computed(() => sentence.value ? t("card.sentence") : isRepetition.value && word.value ? t("card.repetition") : "");

onBeforeUnmount(() => resizeObserver.disconnect());

// Карточка не исчезает, пока над ней курсор. Кроме входа курсора, таймер останавливает и любое
// его движение над карточкой: событие ухода курсора иногда приходит ложно (например, когда
// окно меняет размер под курсором), и без этого карточка исчезла бы прямо под рукой.
function onMouseMove() {
  if (countdownMs.value) stopHideTimer();
}

// Показывает новую карточку в этом же окне: слово, повторение или предложение, со спойлером заново.
// delayMs — пауза перед сетевым переводом (для первой карточки она не нужна).
// presetKind — вид, уже решённый ядром при создании окна.
async function showNextWord(delayMs: number, presetKind?: string) {
  if (!settings.value) return;
  // Перевод предыдущего слова больше не нужен: отменяем и ожидание, и уже ушедший запрос.
  window.clearTimeout(translateTimer);
  translateAbort?.abort();

  // Какой будет карточка, решает ядро: счётчики общие для всех карточек.
  const sequence = ++showSequence;
  const kind = presetKind ?? await invoke<string>("next_card_kind");
  if (sequence !== showSequence) return;

  if (kind === "sentence") {
    const next = await nextSentenceForCard(settings.value);
    if (sequence !== showSequence) return;
    if (next) {
      sentence.value = next;
      sentenceRevealed.value = !settings.value.hideUnderSpoiler;
      isRepetition.value = false;
      useLayout();
      return;
    }
    // Набора нет или он пуст — вместо предложения обычное слово.
  }
  sentence.value = undefined;
  useLayout();

  const learned = marks.value.learned.filter((item) => item !== word.value);
  isRepetition.value = kind === "repetition" && learned.length > 0;
  const next = isRepetition.value
    ? learned[Math.floor(Math.random() * learned.length)]
    : pickRandomWord(settings.value, userLists, marks.value, word.value);
  word.value = next ?? "";
  if (!next) return;
  // Свой перевод из списков пользователя важнее сетевого и не требует интернета.
  translation.value = findOwnTranslation(next, userLists, ownTranslations);
  translationFailed.value = false;
  spoilerMode.value = randomSpoilerMode();
  // Если спойлер выключен в настройках, слово и перевод видны сразу.
  revealed.value = !settings.value.hideUnderSpoiler;
  // Как в расширении, слово-повторение в историю не попадает.
  if (!isRepetition.value) addToHistory(next);
  if (translation.value) return;

  const language = settings.value.translationLanguage;
  translateTimer = window.setTimeout(async () => {
    const abort = new AbortController();
    translateAbort = abort;
    try {
      const translated = await translateWord(next, language, abort.signal);
      if (!abort.signal.aborted) translation.value = translated;
    }
    catch {
      if (abort.signal.aborted) return;
      failureReason.value = currentFailureReason();
      translationFailed.value = true;
    }
  }, delayMs);
}

// Как в расширении: после отметки карточка сразу переходит к следующему слову.
async function markWord(mark: WordMark | "none") {
  marks.value = await setWordMark(word.value, mark);
  showNextWord(TRANSLATE_DELAY_MS);
}

// Меню по правой кнопке: пауза, изменить место карточки или вернуть её в угол по умолчанию.
const menu = ref<{ x: number, y: number }>();

// Открывается по отпусканию правой кнопки, а не по событию contextmenu: то приходит
// не всегда (окно карточки не принимает фокус), а системное меню движка всё равно отключено.
function openMenu(event: MouseEvent) {
  if (event.button !== 2) return;
  // Меню рисуется внутри окна карточки, поэтому его держим в пределах карточки.
  const card = event.currentTarget as HTMLElement;
  const bounds = card.getBoundingClientRect();
  menu.value = {
    x: Math.min(event.clientX - bounds.left, card.clientWidth - 230),
    y: Math.min(event.clientY - bounds.top, card.clientHeight - 122),
  };
  stopHideTimer();
}

function changePosition() {
  menu.value = undefined;
  // Ядро закроет эту карточку и откроет окно, которое можно перетаскивать.
  invoke("start_card_positioning");
}

function resetPosition() {
  menu.value = undefined;
  invoke("reset_card_position");
}

// Смахивание карточки вбок: к ближнему краю экрана — закрыть, от края — пауза.
// Пока тянешь, из-под карточки виден слой с действием; после порога (треть ширины) он
// «загорается», и отпускание выполняет действие. Не дотянул — карточка возвращается.
// Быстрый бросок в любую сторону — закрыть.
const SWIPE_START_PX = 6;
const FLING_PX_PER_MS = 0.6;
const SWIPE_OUT_MS = 200;
// На сколько карточка отъезжает, когда сама показывает подсказку.
const PEEK_PX = 96;
const towardEdge = document.documentElement.dataset.cardSide === "left" ? -1 : 1;
const swipeX = ref(0);
const swiping = ref(false);
// Карточка едет сама (возврат, уход, подсказка), а не за курсором.
const swipeGliding = ref(false);
let swipeStart: { x: number, y: number, id: number } | undefined;
let lastMove = { x: 0, time: 0 };
let velocity = 0;
// После смахивания отпускание кнопки даёт «клик» по карточке — его нужно проглотить.
let suppressClick = false;
let peekTimers: number[] = [];

const swipeWidth = () => cardEl.value?.offsetWidth ?? 376;
const swipeAction = computed(() => {
  if (swipeX.value === 0) return undefined;
  return Math.sign(swipeX.value) === towardEdge ? "close" : "pause";
});
const swipeArmed = computed(() => Math.abs(swipeX.value) >= swipeWidth() / 3);
// Чем дальше карточка уехала, тем она бледнее: так меньше заметно, что её обрезает край окна.
const swipeStyle = computed(() => {
  if (!swiping.value && !swipeGliding.value && swipeX.value === 0) return {};
  const fade = Math.min(Math.abs(swipeX.value) / swipeWidth(), 1) * 0.6;
  return {
    transform: `translateX(${swipeX.value}px)`,
    opacity: leaving.value ? 0 : 1 - fade,
    transition: swipeGliding.value ? `transform ${SWIPE_OUT_MS}ms cubic-bezier(0.2, 0.8, 0.2, 1), opacity ${SWIPE_OUT_MS}ms` : "none",
  };
});

function onPointerDown(event: PointerEvent) {
  suppressClick = false;
  if (event.button !== 0 || leaving.value) return;
  cancelPeek();
  swipeStart = { x: event.clientX, y: event.clientY, id: event.pointerId };
}

function onPointerMove(event: PointerEvent) {
  if (!swipeStart || event.pointerId !== swipeStart.id) return;
  const dx = event.clientX - swipeStart.x;
  const dy = event.clientY - swipeStart.y;
  if (!swiping.value) {
    // Маленький сдвиг — это ещё клик; вертикальное движение — не смахивание.
    if (Math.abs(dx) < SWIPE_START_PX || Math.abs(dx) < Math.abs(dy)) return;
    swiping.value = true;
    swipeGliding.value = false;
    menu.value = undefined;
    stopHideTimer();
    cardEl.value?.setPointerCapture(event.pointerId);
    lastMove = { x: event.clientX, time: event.timeStamp };
    velocity = 0;
  }
  const dt = event.timeStamp - lastMove.time;
  if (dt > 0) velocity = (event.clientX - lastMove.x) / dt;
  lastMove = { x: event.clientX, time: event.timeStamp };
  swipeX.value = dx;
}

function onPointerUp(event: PointerEvent) {
  if (!swipeStart || event.pointerId !== swipeStart.id) return;
  swipeStart = undefined;
  if (!swiping.value) return;
  swiping.value = false;
  suppressClick = true;
  // Скорость считается, только если мышь двигалась прямо перед отпусканием.
  const speed = event.timeStamp - lastMove.time > 80 ? 0 : velocity;
  const flung = Math.abs(speed) > FLING_PX_PER_MS && Math.abs(swipeX.value) > 20 && Math.sign(speed) === Math.sign(swipeX.value);
  if (flung) finishSwipe("close");
  else if (swipeArmed.value && swipeAction.value) finishSwipe(swipeAction.value);
  else {
    glideTo(0);
    // Курсор отпустили за пределами окна — карточка снова начинает отсчёт.
    const outside = event.clientX < 0 || event.clientY < 0 || event.clientX > window.innerWidth || event.clientY > window.innerHeight;
    if (outside) onMouseLeave();
  }
}

function onPointerCancel() {
  if (!swiping.value) return;
  swipeStart = undefined;
  swiping.value = false;
  glideTo(0);
}

function onClickCapture(event: MouseEvent) {
  if (!suppressClick) return;
  suppressClick = false;
  event.stopPropagation();
  event.preventDefault();
}

function glideTo(x: number) {
  swipeGliding.value = true;
  swipeX.value = x;
}

function finishSwipe(action: "close" | "pause") {
  stopHideTimer();
  glideTo((Math.sign(swipeX.value) || towardEdge) * (swipeWidth() + 40));
  window.setTimeout(() => {
    // Ядро поставит паузу и само закроет карточку.
    if (action === "pause") invoke("set_paused", { paused: true });
    else getCurrentWindow().close();
  }, SWIPE_OUT_MS);
}

// Подсказка на первых трёх карточках: карточка сама отъезжает от края и показывает «Пауза»,
// потом к краю — «Закрыть», и возвращается. Любое касание курсором её прерывает.
function playSwipeHint() {
  invoke("mark_swipe_hint_shown");
  const steps: [number, number][] = [[700, -towardEdge * PEEK_PX], [1700, 0], [2200, towardEdge * PEEK_PX], [3200, 0]];
  peekTimers = steps.map(([at, x]) => window.setTimeout(() => glideTo(x), at));
}

function cancelPeek() {
  if (!peekTimers.length) return;
  peekTimers.forEach((timer) => window.clearTimeout(timer));
  peekTimers = [];
  if (!swiping.value) glideTo(0);
}

onBeforeUnmount(() => peekTimers.forEach((timer) => window.clearTimeout(timer)));

// Ядро поставит паузу и закроет эту карточку.
function pauseCards() {
  menu.value = undefined;
  invoke("set_paused", { paused: true });
}

async function openMain() {
  stopHideTimer();
  // С карточки-предложения «Подробнее» открывает страницу «Предложения» на этом же предложении.
  if (sentence.value) await invoke("open_sentences");
  else {
    // Страница слова повторяет спойлер карточки: если его ещё не раскрыли, там будет спрятано то же самое.
    const spoiler = settings.value?.hideUnderSpoiler && !revealed.value ? spoilerMode.value : null;
    await invoke("open_main", { word: encodeURIComponent(word.value), spoiler });
  }
  closeCard();
}

// Упражнение с вариантами есть не у всех предложений своих наборов.
function quizHint(value: Sentence) {
  return hasOptions(value) ? value.hint as HintData : undefined;
}

function onCardClick(kind: Settings["cardClickAction"]) {
  if (settings.value?.cardClickAction === kind) openMain();
}

onMounted(async () => {
  [settings.value, userLists, marks.value, ownTranslations] = await Promise.all([
    getSettings(),
    loadUserLists(),
    getWordMarks(),
    loadOwnTranslations(),
  ]);
  // Отсчёт запускается, когда уже известно, что на карточке — слово или предложение.
  await showNextWord(0, initialKind);
  startHideTimer(visibleMs());
  if (settings.value.swipeHintsShown < 3) playSwipeHint();
});
</script>

<template>
  <div class="card-frame">
    <!-- Слой под карточкой: виден, когда карточку смахивают вбок. Подпись стоит на открывшейся стороне. -->
    <div
      v-if="swipeAction"
      class="swipe-layer"
      :class="[`swipe-layer--${swipeAction}`, swipeX > 0 ? 'swipe-layer--start' : 'swipe-layer--end', { 'swipe-layer--armed': swipeArmed }]"
    >
      <span class="swipe-layer__label text-body-13">
        <svg v-if="swipeAction === 'close'" viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
        </svg>
        <svg v-else viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M6 19h4V5H6zm8-14v14h4V5z" />
        </svg>
        {{ swipeAction === "close" ? t("card.close") : t("swipe.pause") }}
      </span>
    </div>
    <div
      ref="cardEl"
      class="card"
      :class="{ 'card--leaving': leaving, 'card--banded': bandLabel }"
      :style="swipeStyle"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="onPointerCancel"
      @click.capture="onClickCapture"
      @mouseenter="stopHideTimer(); cancelPeek()"
      @mousemove="onMouseMove"
      @mouseleave="menu = undefined; onMouseLeave()"
      @mouseup="openMenu"
      @click="menu ? (menu = undefined) : onCardClick('single')"
      @dblclick="onCardClick('double')"
    >
      <!-- Полоса «LINGOTAB / ПОВТОРЕНИЕ | ПРЕДЛОЖЕНИЕ»: только у повторения и предложения. -->
      <div v-if="bandLabel" class="card__band">
        <span>LINGOTAB</span>
        <span class="card__band-type">/ {{ bandLabel }}</span>
      </div>

      <!-- Крестик один на все виды карточки: справа в первой строке. -->
      <button class="card__close" data-tip-pos="bottom" data-tip-align="end" :data-tip="t('card.close')" :aria-label="t('card.close')" @click.stop="closeCard" @dblclick.stop>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
        </svg>
      </button>

      <!-- Карточка-предложение: перевод сверху, под ним упражнение с вариантами ответа. -->
      <div v-if="sentence" class="card__sentence">
        <p class="card__sentence-translation card__first-line text-heading-18">{{ sentence.translation }}</p>
        <SentenceQuiz v-if="quizHint(sentence)" :key="sentence.id + sentence.text" :hint="quizHint(sentence)!" compact />
        <template v-else>
          <p v-if="sentenceRevealed" class="card__sentence-original text-heading-18">{{ sentence.text }}</p>
          <PrimaryButton v-else class="card__sentence-reveal" @click.stop="sentenceRevealed = true" @dblclick.stop>
            {{ t("card.showOriginal") }}
          </PrimaryButton>
        </template>
      </div>

      <template v-else-if="!word">
        <p class="card__all-learned-title card__first-line text-heading-18">{{ t("card.allLearnedTitle") }}</p>
        <p class="card__all-learned-text text-body-13">{{ t("card.allLearnedText") }}</p>
      </template>

      <!-- Слово и перевод — один блок. Под спойлером на месте спрятанного стоит кнопка «Показать». -->
      <template v-else>
        <div class="card__row card__row--word card__first-line">
          <PrimaryButton v-if="spoilerMode === 'word' && !revealed" class="card__reveal" @click.stop="revealed = true" @dblclick.stop>
            <svg class="card__eye" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5M12 17c-2.76 0-5-2.24-5-5s2.24-5 5-5s5 2.24 5 5s-2.24 5-5 5m0-8c-1.66 0-3 1.34-3 3s1.34 3 3 3s3-1.34 3-3s-1.34-3-3-3" />
            </svg>
            {{ t("card.showWord") }}
          </PrimaryButton>
          <span v-else class="card__word text-heading-32">{{ word }}</span>
        </div>
        <div class="card__row card__row--translation">
          <PrimaryButton v-if="spoilerMode === 'translation' && !revealed" class="card__reveal" @click.stop="revealed = true" @dblclick.stop>
            <svg class="card__eye" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="currentColor" d="M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5M12 17c-2.76 0-5-2.24-5-5s2.24-5 5-5s5 2.24 5 5s-2.24 5-5 5m0-8c-1.66 0-3 1.34-3 3s1.34 3 3 3s3-1.34 3-3s-1.34-3-3-3" />
            </svg>
            {{ t("card.showTranslation") }}
          </PrimaryButton>
          <span v-else-if="translation" class="card__translation text-heading-18">{{ translation }}</span>
          <span v-else-if="translationFailed" class="card__unavailable text-body-13">{{ failureReason === "quota" ? t("tooltip.quota") : t("common.translationUnavailable") }}</span>
          <Skeleton v-else width="170px" height="24px" />
        </div>
      </template>

      <!-- Одна строка действий: решения о слове слева, переход («Подробнее», «Дальше») справа. -->
      <div v-if="word || sentence" class="card__actions">
        <template v-if="word && !sentence">
          <!-- Слово уже в «Изучаю» — следующий шаг для него «Выучил», а не повторное «В изучаемые». -->
          <button
            v-if="!isRepetition && marks.learning.includes(word)"
            class="card__icon"
            data-tip-align="start"
            :data-tip="t('action.markLearned')"
            :aria-label="t('action.markLearned')"
            @click.stop="markWord('learned')"
            @dblclick.stop
          >
            <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10s10-4.48 10-10S17.52 2 12 2m0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8s8 3.59 8 8s-3.59 8-8 8m4.59-12.42L10 14.17l-2.59-2.58L6 13l4 4l8-8z" /></svg>
          </button>
          <button
            v-else
            class="card__icon"
            data-tip-align="start"
            :data-tip="isRepetition ? t('action.backToLearning') : t('action.markLearning')"
            :aria-label="isRepetition ? t('action.backToLearning') : t('action.markLearning')"
            @click.stop="markWord('learning')"
            @dblclick.stop
          >
            <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M17 11v6.97l-5-2.14l-5 2.14V5h6V3H7c-1.1 0-2 .9-2 2v16l7-3l7 3V11zm4-4h-2v2h-2V7h-2V5h2V3h2v2h2z" /></svg>
          </button>
          <button
            class="card__icon"
            data-tip-align="start"
            :data-tip="t('action.ignore')"
            :aria-label="t('action.ignore')"
            @click.stop="markWord('ignored')"
            @dblclick.stop
          >
            <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 7c2.76 0 5 2.24 5 5c0 .65-.13 1.26-.36 1.83l2.92 2.92c1.51-1.26 2.7-2.89 3.43-4.75c-1.73-4.39-6-7.5-11-7.5c-1.4 0-2.74.25-3.98.7l2.16 2.16C10.74 7.13 11.35 7 12 7M2 4.27l2.28 2.28l.46.46A11.8 11.8 0 0 0 1 12c1.73 4.39 6 7.5 11 7.5c1.55 0 3.03-.3 4.38-.84l.42.42L19.73 22L21 20.73L3.27 3zM7.53 9.8l1.55 1.55c-.05.21-.08.43-.08.65c0 1.66 1.34 3 3 3c.22 0 .44-.03.65-.08l1.55 1.55c-.67.33-1.41.53-2.2.53c-2.76 0-5-2.24-5-5c0-.79.2-1.53.53-2.2m4.31-.78l3.15 3.15l.02-.16c0-1.66-1.34-3-3-3z" /></svg>
          </button>
          <!-- Только на карточке повторения: убрать слово из «Выучил», никуда не перенося. -->
          <button
            v-if="isRepetition"
            class="card__icon"
            data-tip-align="start"
            :data-tip="t('action.remove')"
            :aria-label="t('action.remove')"
            @click.stop="markWord('none')"
            @dblclick.stop
          >
            <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M7 11v2h10v-2zm5-9C6.48 2 2 6.48 2 12s4.48 10 10 10s10-4.48 10-10S17.52 2 12 2m0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8s8 3.59 8 8s-3.59 8-8 8" /></svg>
          </button>
        </template>
        <span class="card__spacer" />
        <button class="card__more text-body-13" @click.stop="openMain" @dblclick.stop>
          {{ t("card.more") }}
        </button>
        <button class="card__next text-body-13" @click.stop="showNextWord(TRANSLATE_DELAY_MS)" @dblclick.stop>
          {{ t("action.next") }}
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path fill="currentColor" d="M5 13h11.17l-4.88 4.88c-.39.39-.39 1.03 0 1.42s1.02.39 1.41 0l6.59-6.59a.996.996 0 0 0 0-1.41l-6.58-6.6a.996.996 0 1 0-1.41 1.41L16.17 11H5c-.55 0-1 .45-1 1s.45 1 1 1" />
          </svg>
        </button>
      </div>

      <div
        v-if="menu"
        class="card__menu"
        :style="{ left: `${Math.max(menu.x, 8)}px`, top: `${Math.max(menu.y, 8)}px` }"
        @click.stop
        @dblclick.stop
      >
        <button class="card__menu-item text-body-13" @click="pauseCards">{{ t("pause.cardMenu") }}</button>
        <button class="card__menu-item text-body-13" @click="changePosition">{{ t("position.change") }}</button>
        <button class="card__menu-item text-body-13" @click="resetPosition">{{ t("position.resetLong") }}</button>
      </div>

      <!-- Полоска показывает, сколько карточке осталось висеть; при наведении курсора отсчёт останавливается. -->
      <div
        v-if="countdownMs"
        :key="countdownKey"
        class="card__countdown"
        :style="{ animationDuration: `${countdownMs}ms` }"
      />
    </div>
  </div>
</template>

<style scoped>
/* Окно чуть больше самой карточки: в прозрачных полях рисуется тень. */
.card-frame {
  position: relative;
  height: 100%;
  padding: 12px;
}

/* Слой под карточкой при смахивании. Окно прозрачное, поэтому полупрозрачные цвета
   кладутся поверх сплошного фона карточки, иначе сквозь слой был бы виден рабочий стол. */
.swipe-layer {
  position: absolute;
  inset: 12px;
  display: flex;
  align-items: center;
  padding: 0 28px;
  border-radius: 8px;
  border: 1px solid var(--overlay-strong);
  background: var(--surface-color);
  color: var(--text-secondary);
  transition: background 0.15s ease-out, color 0.15s ease-out;
}
.swipe-layer--start {
  justify-content: flex-start;
}
.swipe-layer--end {
  justify-content: flex-end;
}
.swipe-layer--close.swipe-layer--armed {
  background: linear-gradient(var(--overlay-strong), var(--overlay-strong)), var(--surface-color);
  color: var(--color);
}
.swipe-layer--pause.swipe-layer--armed {
  background: linear-gradient(var(--swipe-pause-color), var(--swipe-pause-color)), var(--surface-color);
  color: var(--color);
}

.swipe-layer__label {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  transition: transform 0.15s cubic-bezier(0.2, 0.9, 0.3, 1.4);
}
.swipe-layer--armed .swipe-layer__label {
  transform: scale(1.15);
}
.swipe-layer__label svg {
  width: 22px;
  height: 22px;
}

.card {
  position: relative;
  touch-action: none;
  padding: 18px 20px 20px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  overflow: hidden;
  border-radius: 8px;
  background: var(--surface-color);
  border: 1px solid var(--overlay-strong);
  box-shadow: var(--float-shadow);
  transition: opacity 200ms ease-in;
}

.card--leaving {
  opacity: 0;
}

/* Под полосой «LINGOTAB / …» содержимое опускается на её высоту (20). */
.card--banded {
  padding-top: 36px;
}

/* Полоса особых карточек. Consolas есть в каждой Windows, программа его не везёт с собой. */
.card__band {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 20px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 12px;
  background: var(--swipe-pause-color);
  font-family: Consolas, "Cascadia Mono", monospace;
  font-size: 11px;
  line-height: 16px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color);
  white-space: nowrap;
}
.card__band-type {
  color: var(--band-text-color);
}
/* Подпись выравнивается по высоте заглавных букв, а не по строке со «свободным местом»
   над и под буквами: тогда она ровно по центру полосы (как «обрезка текста» в макете). */
.card__band span {
  text-box: trim-both cap alphabetic;
}

/* Крестик — справа в первой строке у любой карточки; первая строка оставляет ему место. */
.card__close {
  position: absolute;
  top: 18px;
  right: 20px;
  z-index: 1;
  display: inline-flex;
  padding: 2px;
  border: none;
  border-radius: 4px;
  background: none;
  color: var(--text-tertiary);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.card--banded .card__close {
  top: 36px;
}
.card__close:hover {
  background: var(--overlay-strong);
  color: var(--color);
}
.card__close svg {
  width: 16px;
  height: 16px;
}
.card__first-line {
  padding-right: 30px;
}

/* Слово и перевод: высота строк одинаковая в раскрытом виде и под спойлером, карточка не прыгает. */
.card__row {
  display: flex;
  align-items: center;
  min-width: 0;
}
.card__row--word {
  min-height: 32px;
}
.card__row--translation {
  min-height: 30px;
}

/* Кнопка «Показать» на месте спрятанного: 30 px, как строка, которую она заменяет. */
.card .card__reveal {
  padding-top: 6px;
  padding-bottom: 6px;
}

.card__eye {
  width: 16px;
  height: 16px;
}

.card__word,
.card__translation {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  /* Обрезка нужна для многоточия у длинных слов, но при плотном межбуквенном расстоянии
     последняя буква чуть выступает вправо. Запас внутри и такой же отступ наружу дают ей место,
     не сдвигая текст. */
  padding-right: 4px;
  margin-right: -4px;
}

/* Хвосты букв (g, y, p) и надстрочные знаки не должны обрезаться: запас внутри, отступ наружу.
   Строка у стиля Heading/32 — 40 px, а строка слова на карточке — 32 (как в макете):
   лишние 8 px убраны отрицательным отступом, по 4 сверху и снизу. */
.card__word {
  padding-top: 6px;
  padding-bottom: 6px;
  margin-top: -10px;
  margin-bottom: -10px;
}

/* Перевод — светло-фиолетовый: главный ответ на карточке. */
.card__translation {
  color: var(--select-check-color);
}

.card__unavailable {
  color: var(--text-tertiary);
}

/* Строка действий внизу. */
.card__actions {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-top: 12px;
}
.card__spacer {
  flex: 1;
}

/* Значки отметок: «В изучаемые», «Скрыть слово», «Убрать из Выучил». */
.card__icon {
  display: inline-flex;
  padding: 4px;
  border: none;
  border-radius: 4px;
  background: var(--overlay-weak);
  color: var(--color);
  transition: background-color 0.13s ease-in-out, color 0.13s ease-in-out;
}
.card__icon:hover {
  background: var(--overlay-strong);
}
.card__icon svg {
  width: 18px;
  height: 18px;
}

/* «Подробнее» не главное: бледное, ярче, когда курсор над карточкой. */
.card__more {
  padding: 0 6px 0 0;
  flex-shrink: 0;
  border: none;
  background: none;
  color: var(--text-tertiary);
  transition: color 0.13s ease-in-out;
}
.card:hover .card__more {
  color: var(--text-secondary);
}
.card .card__more:hover {
  color: var(--color);
}

/* Кнопка «Дальше» из расширения (Actions.vue), уменьшенная под карточку. */
.card__next {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 4px 6px 4px 10px;
  border-radius: 4px;
  border: 1px solid var(--accent-color-hover);
  background: var(--accent-color-tint);
  color: var(--next-btn-text);
  white-space: nowrap;
  transition: background-color 0.15s ease-in-out, color 0.15s ease-in-out;
}
.card__next:hover {
  background: var(--accent-color);
  border-color: var(--accent-color);
  color: var(--on-accent-color);
}
.card__next svg {
  width: 16px;
  height: 16px;
}

.card__sentence {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

/* Перевод — главный текст карточки: его нужно перевести. Английское предложение
   с пропуском под ним — второстепенное. */
.card__sentence-translation {
  margin: 0;
  color: var(--color);
  user-select: text;
}

.card__sentence-original {
  margin: 0;
  color: var(--color);
  user-select: text;
}

.card__sentence-reveal {
  align-self: flex-start;
}

.card__all-learned-title,
.card__all-learned-text {
  margin: 0;
}
.card__all-learned-text {
  color: var(--text-secondary);
}

/* Меню по правой кнопке. Рисуется внутри карточки: за её пределы окно не выходит. */
.card__menu {
  position: absolute;
  z-index: 2;
  display: flex;
  flex-direction: column;
  width: 222px;
  padding: 4px;
  border-radius: 8px;
  background: var(--surface-color);
  border: 1px solid var(--overlay-strong);
  box-shadow: var(--float-shadow);
}

.card__menu-item {
  padding: 8px 10px;
  border: none;
  border-radius: 4px;
  background: none;
  color: var(--color);
  text-align: left;
  white-space: nowrap;
}
.card__menu-item:hover {
  background: var(--overlay-strong);
}

/* Полоска времени — всегда сверху: по краю карточки или сразу под полосой. */
.card__countdown {
  position: absolute;
  left: 0;
  top: 0;
  height: 2px;
  width: 100%;
  background: var(--accent-color);
  transform-origin: left;
  animation: countdown linear forwards;
}



.card--banded .card__countdown {
  top: 20px;
}

@keyframes countdown {
  to {
    transform: scaleX(0);
  }
}
</style>

<style>
/* Анимации появления карточки на выбор (настройка cardAnimation). Атрибуты на <html>
   выставляет main.ts до первой отрисовки: CSS-анимация стартует в момент появления элемента.
   Без атрибута — «Выезд снизу», как было раньше. */
.card-frame > .card {
  animation: lt-card-in-up 200ms ease-out;
}
html[data-card-animation="slide-side"] .card-frame > .card {
  animation: lt-card-in-side 520ms cubic-bezier(0.16, 1, 0.3, 1);
}
html[data-card-animation="slide-side"][data-card-side="left"] .card-frame > .card {
  animation-name: lt-card-in-side-left;
}
html[data-card-animation="fade"] .card-frame > .card {
  animation: lt-card-in-fade 360ms ease-out;
}
html[data-card-animation="pop"] .card-frame > .card {
  animation: lt-card-in-pop 240ms cubic-bezier(0.2, 0.9, 0.3, 1.25);
}
html[data-card-animation="none"] .card-frame > .card {
  animation: none;
}

@keyframes lt-card-in-up {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
}

/* Выезд сбоку: карточка начинает целиком за краем окна (своя ширина + поле окна 12px с запасом)
   и въезжает на место с плавным торможением. Край окна при этом её обрезает, поэтому она
   словно выезжает из-за края экрана (по умолчанию окно стоит вплотную к нему). */
@keyframes lt-card-in-side {
  from {
    transform: translateX(calc(100% + 24px));
  }
}

@keyframes lt-card-in-side-left {
  from {
    transform: translateX(calc(-100% - 24px));
  }
}

@keyframes lt-card-in-fade {
  from {
    opacity: 0;
  }
}

@keyframes lt-card-in-pop {
  from {
    opacity: 0;
    transform: scale(0.9);
  }
}
</style>
