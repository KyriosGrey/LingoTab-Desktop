[Українська](README.uk.md) · [Русский](README.ru.md) · **English**

# LingoTab Desktop

> Learn English words in small portions while you work.

<img src="media/screenshot.png" alt="LingoTab Desktop: the word page with translation, examples and a review strip" width="100%">

---

LingoTab Desktop is a small Windows app that lives in the tray and, from time to time, shows a card with an English word and its translation in the corner of the screen. It brings everything the [LingoTab browser extension](https://github.com/KyriosGrey/LingoTab) can do to the desktop: you don't need to open a new tab — the words come to you.

---

### Download

* **⬇️ [Latest release](https://github.com/KyriosGrey/LingoTab-Desktop/releases/latest)** — download `LingoTab.exe` and run it. No installation needed.
* **Windows 10 or 11.** The app uses Microsoft Edge WebView2, which is already part of Windows 11 and of most up-to-date Windows 10 systems.
* **Windows may warn you on the first start** ("Windows protected your PC"), because the app is not code-signed. Click "More info" → "Run anyway".
* **Portable:** everything the app saves lives in the `data` folder next to `LingoTab.exe`. To move to another computer, copy the folder; to remove the app, delete it.

---

### Main features

* **🃏 A card in the corner of the screen** — on a schedule, with a word and its translation. A spoiler can hide the word or the translation so you can test yourself first. Swipe the card to the screen edge to close it, or away from the edge to pause the cards.
* **🤫 Do not disturb** — no cards during full-screen games and videos, presentations or Focus sessions. You can also pause the cards from the tray.
* **📍 Your place and size** — drag the card anywhere on the screen and set its size; the main window has its own scale.
* **🗣 Pronunciation, meanings and examples** — definitions from Wiktionary or the Free Dictionary API, and real sentences with translations made by people (Tatoeba).
* **🌍 Translation into 100+ languages** — with a backup service when the main one is unavailable. On the first start the translation language follows your Windows language.
* **✏️ Your own translations and examples** — correct any translation or add your own words in any language; your version always wins and works offline.
* **✅ Learning, Learned and Hidden lists** — with import and export compatible with the browser extension, and a ready-made AI prompt to fill in translations and examples.
* **🔄 Review** — learned words come back from time to time, on the cards and in a review strip above the word.
* **📘 Word lists** — over 16,000 words from GMAT, GRE, Longman, Oxford, SAT and TOEFL, plus your own lists as JSON files.
* **🧩 Smart Sentences** — grammar practice on ready-made sentences with answer options, a built-in pack in 10 languages, your own packs made with an AI chat, and a grammar reference for 17 tenses and structures.
* **📴 Works offline** — translations, meanings and examples you have seen are saved to disk.
* **🌐 12 interface languages** — English, Ukrainian, Russian, Polish, German, French, Spanish, Portuguese, Japanese, Chinese, Korean and Hindi. By default the app follows your Windows language.
* **🎨 Dark and light themes** — or follow the system.
* **🪶 Light on resources** — about 7 MB of memory while it waits in the tray.

---

### 🎙 AI dialogs

Short conversations in English with an AI partner — by voice or in a chat — so you don't just know the words, you use them.

* **Press and speak** — press the button and talk, press it again to finish your reply. The partner answers by voice, and the whole conversation is shown as text in the chat.
* **Chat** — the same conversation in writing: type your messages instead of speaking. Handy where you can't talk out loud, or when you want time to think over a sentence. Typos and punctuation aren't corrected — grammar only.
* **Corrections right in the chat** — a corrected version appears under your reply: changed words are highlighted, the explanation appears on hover. The partner never corrects you out loud or interrupts the flow.
* **Topic, goal and reply limit** — each conversation takes a random topic from your list; a goal and the number of replies are optional. When the goal is reached or the replies run out, the partner says goodbye on its own.
* **Make it yours** — the partner's voice, your level, the grammar you want to practise and words you'd like to use. Everything is set in plain text.
* **Needs a Google Gemini key** — it's free, and you can get one in [Google AI Studio](https://aistudio.google.com/apikey) in a couple of minutes. The key is stored only in the `data` folder. Your voice and replies go to Google under your key; on the free tier Google may use them to improve its models. The app itself doesn't save conversations.
* **Needs an internet connection**, plus a microphone for voice conversations.

---

### Build from source

You need [Node.js](https://nodejs.org/) 20+ and [Rust](https://www.rust-lang.org/tools/install) (stable), plus the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/).

```
npm install
npm run tauri dev                         # run in development mode
npm run tauri build -- --no-bundle        # build src-tauri/target/release/lingotab-desktop.exe
```

How the app is put together — windows, the core, data files, styles, translations — is described in [ARCHITECTURE.md](ARCHITECTURE.md) (in Russian).

---

### Support me

If you found this app useful, please consider supporting me. I plan to continue improving it, and your support will help make that possible. Thank you.

<a href="https://ko-fi.com/kyriosgrey"><img src="src/assets/support_me_on_kofi_red.png" alt="Support me on Ko-fi" height="36"></a>

---

### Credits:

* Word definitions and pronunciation come from [Wiktionary](https://www.wiktionary.org/) (via the Wikimedia and Wiktionary APIs), with [Free Dictionary API](https://github.com/meetDeveloper/freeDictionaryAPI) as a fallback source.
* Usage examples come from [Tatoeba](https://tatoeba.org/), a collection of sentences translated by volunteers, licensed under [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/).
* Voice dialogs run on [Google Gemini](https://ai.google.dev/).
* Built with [Tauri](https://tauri.app/) and [Vue](https://vuejs.org/).
* The word lists and the original idea come from the [LingoTab extension](https://github.com/KyriosGrey/LingoTab).
