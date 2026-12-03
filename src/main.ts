import { createApp } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App.vue";
import { refreshUiLanguage } from "./i18n";
import { getSettings } from "./settings";
import { applyTheme } from "./theme";
import "./styles/index.css";

// Делаем фон окна карточки прозрачным до первой отрисовки, чтобы не мигал тёмный прямоугольник.
if (getCurrentWindow().label.startsWith("card")) {
  document.documentElement.classList.add("card-window");
}

// Встроенное меню движка по правой кнопке («Обновить», «Просмотреть код») программе не нужно.
// В полях ввода оно остаётся: там это привычные «Вставить» и «Копировать».
document.addEventListener("contextmenu", (event) => {
  if (!(event.target as HTMLElement).closest("input, textarea")) event.preventDefault();
});

// Язык интерфейса и тему узнаём до первой отрисовки, чтобы окно не мигало
// английским текстом и чужой темой.
Promise.all([
  refreshUiLanguage(),
  getSettings().then((settings) => {
    applyTheme(settings.theme);
    // Для карточки: какой анимацией появляться и с какой стороны выезжать
    // (с той, к которой карточка ближе на экране).
    document.documentElement.dataset.cardAnimation = settings.cardAnimation;
    document.documentElement.dataset.cardSide = window.screenX + window.outerWidth / 2 < screen.width / 2 ? "left" : "right";
  }),
]).finally(() => createApp(App).mount("#app"));
