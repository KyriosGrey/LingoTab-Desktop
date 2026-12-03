import { createApp } from "vue";
import StyleGuide from "./StyleGuide.vue";
import { uiLanguage } from "../i18n";
import "../styles/index.css";

// Подписи компонентов — по-русски, как в макетах (в программе язык приходит от ядра).
uiLanguage.value = "ru";

createApp(StyleGuide).mount("#app");
