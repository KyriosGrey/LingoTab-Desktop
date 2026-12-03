// Проверка новых версий (03.12.2026). Программа спрашивает у GitHub последний релиз репозитория
// KyriosGrey/LingoTab-Desktop: один небольшой запрос, без входа (лимит GitHub — 60 запросов
// в час с одного адреса, нам хватает с огромным запасом).
//
// Когда: при открытии главного окна, если с прошлой проверки прошло больше суток, и по кнопке
// на странице «История обновлений». В трее программа ничего не проверяет — так она остаётся лёгкой.
// Результат запоминается в хранилище окна (папка data\webview), поэтому «Доступна версия»
// видно и без интернета, пока программу не обновят.
import { ref } from "vue";
import PATCH_NOTES from "./data/patchNotes";
import { fetchWithTimeout } from "./translate/fetchWithTimeout";

const LATEST_RELEASE_API = "https://api.github.com/repos/KyriosGrey/LingoTab-Desktop/releases/latest";
// Страница всех релизов — запасная ссылка, если у релиза почему-то нет своей.
export const RELEASES_URL = "https://github.com/KyriosGrey/LingoTab-Desktop/releases";
const CHECK_EVERY_MS = 24 * 60 * 60 * 1000;
const STORAGE_KEY = "lingotab.updateCheck";

export const CURRENT_VERSION = PATCH_NOTES[0].version;

// idle — ещё не проверяли в этот раз; checking — идёт проверка по кнопке; latest — новее нет;
// available — есть новая версия; error — проверка по кнопке не удалась.
export type UpdateStatus = "idle" | "checking" | "latest" | "available" | "error";

export const updateStatus = ref<UpdateStatus>("idle");
export const latestVersion = ref("");
export const latestUrl = ref(RELEASES_URL);

interface SavedCheck {
  checkedAt: number
  version: string
  url: string
}

// "v1.2.0" и "1.2.0" — одно и то же; сравниваем числа по частям.
function isNewer(candidate: string, current: string) {
  const parts = (value: string) => value.replace(/^v/i, "").split(".").map((part) => Number.parseInt(part, 10) || 0);
  const a = parts(candidate);
  const b = parts(current);
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0);
  }
  return false;
}

function readSaved(): SavedCheck | undefined {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null") ?? undefined;
  }
  catch {
    return undefined;
  }
}

function save(check: SavedCheck) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(check));
  }
  catch {
    // Хранилище недоступно — просто проверим ещё раз в следующий раз.
  }
}

function apply(saved: SavedCheck) {
  if (isNewer(saved.version, CURRENT_VERSION)) {
    latestVersion.value = saved.version.replace(/^v/i, "");
    latestUrl.value = saved.url || RELEASES_URL;
    updateStatus.value = "available";
  }
  else if (updateStatus.value === "available") {
    // Программу обновили, а в памяти осталась старая находка.
    updateStatus.value = "idle";
  }
}

// Запоминание из прошлых проверок показываем сразу, ещё до сети.
const initial = readSaved();
if (initial) apply(initial);

async function fetchLatest(): Promise<SavedCheck> {
  const response = await fetchWithTimeout(LATEST_RELEASE_API, 8000, { headers: { Accept: "application/vnd.github+json" } });
  if (!response.ok) throw new Error(`GitHub ${response.status}`);
  const release = await response.json() as { tag_name?: string, html_url?: string };
  if (!release.tag_name) throw new Error("no tag");
  return { checkedAt: Date.now(), version: release.tag_name, url: release.html_url ?? RELEASES_URL };
}

// Проверка по кнопке: показывает «Проверяем…», затем результат или ошибку.
export async function checkForUpdates() {
  if (updateStatus.value === "checking") return;
  updateStatus.value = "checking";
  try {
    const saved = await fetchLatest();
    save(saved);
    updateStatus.value = "latest";
    apply(saved);
  }
  catch {
    updateStatus.value = "error";
  }
}

// Тихая проверка при открытии окна: не чаще раза в сутки, ошибки не показываются.
export async function checkForUpdatesInBackground() {
  const saved = readSaved();
  if (saved && Date.now() - saved.checkedAt < CHECK_EVERY_MS) return;
  try {
    const fresh = await fetchLatest();
    save(fresh);
    apply(fresh);
  }
  catch {
    // Нет сети — попробуем при следующем открытии окна.
  }
}
