// Смахивание карточки вбок. Карточка подключает его так: const swipe = useCardSwipe({...}),
// а в разметке вешает обработчики указателя на саму карточку и показывает SwipeLayer.
import { computed, onBeforeUnmount, ref, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

// Смахивание карточки вбок: к ближнему краю экрана — закрыть, от края — пауза.
// Пока тянешь, из-под карточки виден слой с действием; после порога (треть ширины) он
// «загорается», и отпускание выполняет действие. Не дотянул — карточка возвращается.
// Быстрый бросок в любую сторону — закрыть.
const SWIPE_START_PX = 6;
const FLING_PX_PER_MS = 0.6;
const SWIPE_OUT_MS = 200;
// На сколько карточка отъезжает, когда сама показывает подсказку.
const PEEK_PX = 96;

export function useCardSwipe(options: {
  cardEl: Ref<HTMLElement | undefined>;
  leaving: Ref<boolean>;
  // Смахивание началось или завершается: карточка прячет меню и останавливает отсчёт.
  onSwipeStart: () => void;
  // Кнопку отпустили за пределами окна, не дотянув: карточка снова начинает отсчёт.
  onReleasedOutside: () => void;
}) {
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

  const swipeWidth = () => options.cardEl.value?.offsetWidth ?? 376;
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
      opacity: options.leaving.value ? 0 : 1 - fade,
      transition: swipeGliding.value ? `transform ${SWIPE_OUT_MS}ms cubic-bezier(0.2, 0.8, 0.2, 1), opacity ${SWIPE_OUT_MS}ms` : "none",
    };
  });

  function onPointerDown(event: PointerEvent) {
    suppressClick = false;
    if (event.button !== 0 || options.leaving.value) return;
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
      options.onSwipeStart();
      options.cardEl.value?.setPointerCapture(event.pointerId);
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
      if (outside) options.onReleasedOutside();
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
    options.onSwipeStart();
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

  return {
    swipeX, swiping, swipeAction, swipeArmed, swipeStyle,
    onPointerDown, onPointerMove, onPointerUp, onPointerCancel, onClickCapture,
    cancelPeek, playSwipeHint,
  };
}
