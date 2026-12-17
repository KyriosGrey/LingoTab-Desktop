// Подгонка размера заголовка-слова под ширину строки на странице слова.
import { nextTick, onBeforeUnmount, onMounted, ref, watch, type Ref, type WatchSource } from "vue";

// Длинное слово не помещается в строку с кнопками: шрифт уменьшается ровно настолько,
// чтобы слово влезло, но не мельче WORD_MIN_FONT. Если и этого мало — многоточие,
// полное слово видно в подсказке. Ширина текста растёт пропорционально размеру шрифта,
// поэтому нужный размер считается одним делением.
const WORD_FONT = 56;
const WORD_MIN_FONT = 32;

// headwordEl — строка со словом и кнопками, wordEl — само слово;
// changes — что ещё меняет ширину слова (новое слово, спойлер, кнопка звука).
export function useFitWord(headwordEl: Ref<HTMLElement | undefined>, wordEl: Ref<HTMLElement | undefined>, changes: WatchSource[]) {
  const isWordCut = ref(false);

  function fitWord() {
    const el = wordEl.value;
    if (!el) return;
    el.style.fontSize = "";
    isWordCut.value = false;
    if (el.scrollWidth <= el.clientWidth) return;
    // Запас 2 %: ширины округляются до пикселя, и размер «впритык» иногда всё же даёт многоточие.
    const size = Math.max(WORD_MIN_FONT, Math.floor(WORD_FONT * 0.98 * el.clientWidth / el.scrollWidth));
    el.style.fontSize = `${size}px`;
    isWordCut.value = el.scrollWidth > el.clientWidth;
  }

  // Пересчёт — при новом слове, после раскрытия спойлера, при изменении ширины окна
  // и когда догрузится шрифт Inter: до этого слово меряется запасным шрифтом другой ширины.
  const headwordObserver = new ResizeObserver(() => fitWord());
  onMounted(() => {
    if (headwordEl.value) headwordObserver.observe(headwordEl.value);
    document.fonts.addEventListener("loadingdone", fitWord);
    document.fonts.ready.then(fitWord);
  });
  onBeforeUnmount(() => {
    headwordObserver.disconnect();
    document.fonts.removeEventListener("loadingdone", fitWord);
  });
  watch(changes, async () => {
    await nextTick();
    fitWord();
  });

  return { isWordCut };
}
