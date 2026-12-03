import { getCurrentWindow } from "@tauri-apps/api/window";

// Тема оформления. Цвета обеих тем лежат в src/styles/index.css: тёмная — значения по умолчанию,
// светлая — переопределения в классе .light на <body>, как в расширении.
export type ThemeSetting = "dark" | "light" | "auto";

const systemPrefersLight = window.matchMedia("(prefers-color-scheme: light)");
let currentSetting: ThemeSetting = "dark";

function resolve(setting: ThemeSetting): "dark" | "light" {
  if (setting === "auto") return systemPrefersLight.matches ? "light" : "dark";
  return setting;
}

// Применяет тему к окну. Вызывается до первой отрисовки (main.ts) и при смене настройки.
export function applyTheme(setting: ThemeSetting) {
  currentSetting = setting;
  const theme = resolve(setting);
  document.body.classList.toggle("light", theme === "light");

  // Системным частям окна (тень, меню окна по Alt+Space) тему нужно сообщить отдельно.
  // У карточки права менять тему окна не выданы, поэтому ошибку пропускаем.
  getCurrentWindow().setTheme(setting === "auto" ? null : theme).catch(() => {});
}

// В режиме «Авто» окно следит за темой системы и переключается вместе с ней.
systemPrefersLight.addEventListener("change", () => {
  if (currentSetting === "auto") applyTheme("auto");
});
