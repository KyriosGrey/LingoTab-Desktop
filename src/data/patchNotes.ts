// История обновлений программы. Новые версии добавляются в начало списка.
// Текст записи хранится по языкам интерфейса; если для языка записи нет, показывается английская.
type Localized<T> = { en: T } & Record<string, T>;

export interface PatchNote {
  version: string
  // Год и месяц выпуска, например "2026-11".
  date: string
  // Короткий абзац перед списком, необязательный.
  intro?: Localized<string>
  // Список «Новое».
  changes: Localized<string[]>
}

const PATCH_NOTES: PatchNote[] = [
  {
    version: "1.2.1",
    date: "2026-12",
    changes: {
      en: ["Internal code cleanup: the core, the card and the word page are split into smaller parts. Nothing changes on the outside."],
      ru: ["Внутренняя переработка кода: ядро, карточка и страница слова разложены на отдельные части. Внешне ничего не меняется."],
      uk: ["Внутрішня переробка коду: ядро, картка й сторінка слова розкладені на окремі частини. Зовні нічого не змінюється."],
    },
  },
  {
    version: "1.2.0",
    date: "2026-12",
    changes: {
      en: [
        "Chat in Dialogs: the same conversation with the AI partner, but in writing — type messages instead of speaking. Settings are shared with the voice conversation; corrections cover grammar only (typos and punctuation are left alone).",
        "The partner no longer repeats its goodbye after ending a voice conversation.",
      ],
      ru: [
        "Чат в «Диалогах»: тот же разговор с ИИ-собеседником, но перепиской — сообщения пишутся, а не произносятся. Настройки общие с голосовым разговором, исправляется только грамматика (опечатки и пунктуация не трогаются).",
        "Собеседник больше не повторяет прощание после окончания голосового разговора.",
      ],
      uk: [
        "Чат у «Діалогах»: та сама розмова з ШІ-співрозмовником, але листуванням — повідомлення пишуться, а не вимовляються. Налаштування спільні з голосовою розмовою, виправляється лише граматика (одруківки й пунктуація не чіпаються).",
        "Співрозмовник більше не повторює прощання після завершення голосової розмови.",
      ],
    },
  },
  {
    version: "1.1.0",
    date: "2026-12",
    changes: {
      en: [
        "Dialogs: short voice conversations in English with an AI partner (Google Gemini, your own free key). Random topic, optional goal and reply limit, partner voice and prompt settings.",
        "Corrections right in the chat: mistakes in your replies are fixed under them, changed words are highlighted, the explanation appears on hover.",
        "Learned from the word page: for a word you are learning, the checkmark marks it as learned; click again to return it to Learning.",
      ],
      ru: [
        "Диалоги: короткие голосовые разговоры на английском с ИИ-собеседником (Google Gemini, ваш бесплатный ключ). Случайная тема, цель и лимит реплик по желанию, настройки голоса и промта.",
        "Исправления прямо в чате: ошибки в ваших репликах исправляются под ними, изменённые слова подсвечены, пояснение — по наведению.",
        "«Выучил» на странице слова: у изучаемого слова галочка отправляет его в выученные, повторный клик возвращает в изучаемые.",
      ],
      uk: [
        "Діалоги: короткі голосові розмови англійською з ШІ-співрозмовником (Google Gemini, ваш безкоштовний ключ). Випадкова тема, мета й ліміт реплік за бажанням, налаштування голосу та запиту.",
        "Виправлення просто в чаті: помилки у ваших репліках виправляються під ними, змінені слова підсвічено, пояснення — при наведенні.",
        "«Вивчено» на сторінці слова: у слова, яке ви вивчаєте, галочка позначає його вивченим, повторне натискання повертає до вивчення.",
      ],
    },
  },
  {
    version: "1.0.0",
    date: "2026-11",
    intro: {
      en: "Everything the browser extension can do is now in a standalone app (pronunciation, meanings and examples, translation into 100+ languages, your own translations, Learning, Learned and Hidden lists, import and export, review, Smart Sentences, history, themes, interface language).",
      ru: "Все возможности браузерного расширения теперь в отдельной программе (произношение, значения и примеры, перевод на 100+ языков, свои переводы, списки «Изучаю», «Выучил» и «Скрытые», импорт и экспорт, повторение, Smart Sentences, история, темы, язык интерфейса).",
      uk: "Усі можливості браузерного розширення тепер в окремій програмі (вимова, значення і приклади, переклад понад 100 мовами, власні переклади, списки «Вивчаю», «Вивчено» і «Приховані», імпорт і експорт, повторення, Smart Sentences, історія, теми, мова інтерфейсу).",
    },
    changes: {
      en: [
        "A pop-up card in the corner of the screen on a schedule (spoiler, Next, word marks, timer, swipe away).",
        "Runs from the tray (pause cards, start with Windows).",
        "Do not disturb (no cards during games, videos, presentations and Focus).",
        "Card position and size (drag it anywhere on the screen, separate window scale).",
        "Your own word lists (files in the app folder, AI prompt).",
        "Works offline (translations, meanings and examples are saved to disk).",
        "Portable app (everything is kept in its folder, no installation needed).",
      ],
      ru: [
        "Карточка-уведомление в углу экрана по расписанию (спойлер, «Дальше», отметки слов, таймер, смахивание).",
        "Работа из трея (пауза карточек, автозапуск вместе с Windows).",
        "Режим «Не мешать» (карточка не появляется в играх, видео, презентациях и при фокусировке).",
        "Место и масштаб карточки (перетаскивание в любое место экрана, отдельный масштаб окна).",
        "Свои списки слов (файлы в папке программы, запрос для ИИ).",
        "Работа без интернета (переводы, значения и примеры сохраняются на диск).",
        "Переносная программа (всё хранится в её папке, установка не нужна).",
      ],
      uk: [
        "Картка-сповіщення в куті екрана за розкладом (спойлер, «Далі», позначки слів, таймер, змахування).",
        "Робота з трею (пауза карток, автозапуск разом із Windows).",
        "Режим «Не заважати» (картка не з’являється в іграх, відео, презентаціях і під час фокусування).",
        "Місце і масштаб картки (перетягування в будь-яке місце екрана, окремий масштаб вікна).",
        "Власні списки слів (файли в папці програми, запит для ШІ).",
        "Робота без інтернету (переклади, значення і приклади зберігаються на диск).",
        "Портативна програма (усе зберігається в її папці, встановлення не потрібне).",
      ],
    },
  },
];

export default PATCH_NOTES;
