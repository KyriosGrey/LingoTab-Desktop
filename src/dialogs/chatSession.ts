// Текстовый разговор («Чат» на странице «Диалоги»): та же идея, что у голосового (session.ts),
// но переписка с обычной текстовой моделью Gemini по тому же ключу. Без звука и микрофона.
//
// Как идёт чат:
// - собеседник начинает сам (служебное сообщение "Start the conversation now.");
// - каждое сообщение пользователя уходит модели вместе со всей перепиской и сразу — исправителю;
// - к последнему сообщению (лимит реплик) программа приписывает пометку «попрощайся»: в чате
//   нет записи, во время которой пометка могла бы помешать, как в голосе;
// - разговор заканчивается, когда собеседник вызвал end_conversation, ответил на последнее
//   сообщение или пользователь нажал «Завершить».
import { reactive } from "vue";
import { buildPrompt, END_TOOL } from "./prompt";
import { createCorrector, TEXT_MODEL } from "./corrector";
import type { ErrorKind, Message, Phase, Status } from "./types";
import type { Settings } from "../settings";

const URL = `https://generativelanguage.googleapis.com/v1beta/models/${TEXT_MODEL}:generateContent`;
const START_NOTE = "Start the conversation now.";
const LAST_MESSAGE_NOTE = "(Note from the app, not from the learner: this is the learner's last message. Reply to it briefly, say goodbye in the same message without asking anything, then call end_conversation.)";

interface Turn {
  role: "user" | "model"
  parts: unknown[]
}

export function createChatSession() {
  const state = reactive({
    phase: "idle" as Phase,
    status: "aiStarts" as Status,
    error: undefined as ErrorKind | undefined,
    errorDetail: "",
    messages: [] as Message[],
    turns: 0,
    maxTurns: 8,
    // У чата нет записи; поле нужно экрану, общему с голосом.
    recording: false,
    // Можно отправить сообщение: собеседник ответил и разговор не заканчивается.
    canTalk: false,
  });
  const corrector = createCorrector("written");

  let settings: Settings;
  let systemPrompt = "";
  let explainIn = "English";
  let history: Turn[] = [];
  let lastAiText = "";
  let nextId = 1;
  // Номер разговора: ответы, пришедшие от прошлого (закрытого) разговора, отбрасываются.
  let generation = 0;
  let controller: AbortController | null = null;

  function addMessage(role: Message["role"], text: string, pending: boolean): Message {
    state.messages.push({ id: nextId++, role, text, pending });
    // Возвращается реактивная копия из массива, чтобы изменения сразу попадали на экран.
    return state.messages[state.messages.length - 1];
  }

  function start(current: Settings, topic: string, explanationLanguage: string) {
    cleanup();
    settings = current;
    explainIn = explanationLanguage;
    systemPrompt = buildPrompt(current, topic, "chatService");
    history = [{ role: "user", parts: [{ text: START_NOTE }] }];
    lastAiText = "";
    Object.assign(state, {
      phase: "active", status: "aiStarts", error: undefined, errorDetail: "",
      messages: [], turns: 0, maxTurns: current.dialogMaxTurns, recording: false, canTalk: false,
    });
    requestReply(false);
  }

  function send(text: string) {
    const said = text.trim();
    if (!said || !state.canTalk) return;
    const message = addMessage("user", said, false);
    message.previousAi = lastAiText;
    corrector.check(message, settings, explainIn);
    state.turns++;
    const last = state.turns >= state.maxTurns;
    history.push({ role: "user", parts: [{ text: last ? `${said}\n\n${LAST_MESSAGE_NOTE}` : said }] });
    requestReply(last);
  }

  async function requestReply(last: boolean) {
    const myGeneration = generation;
    state.canTalk = false;
    state.status = last ? "goodbye" : state.messages.length ? "typing" : "aiStarts";
    const reply = addMessage("ai", "", true);
    controller = new AbortController();
    try {
      const response = await fetch(URL, {
        method: "POST",
        signal: controller.signal,
        headers: { "Content-Type": "application/json", "x-goog-api-key": settings.geminiKey },
        body: JSON.stringify({
          systemInstruction: { parts: [{ text: systemPrompt }] },
          contents: history,
          tools: [END_TOOL],
        }),
      });
      const data = await response.json();
      if (myGeneration !== generation) return;
      if (data.usageMetadata) console.debug("dialogs: chat usage", data.usageMetadata);
      if (!response.ok) {
        const detail = data.error?.message ?? String(response.status);
        const kind: ErrorKind = response.status === 429 || /quota|exhausted|rate/i.test(detail) ? "limit"
          : response.status === 401 || response.status === 403 || /api key|permission|unauth/i.test(detail) ? "key"
            : "connection";
        fail(kind, detail);
        return;
      }

      const parts: { text?: string, functionCall?: { name: string } }[] = data.candidates?.[0]?.content?.parts ?? [];
      const text = parts.map((part) => part.text ?? "").join("").trim();
      const ended = parts.some((part) => part.functionCall?.name === "end_conversation");
      // В переписку уходит только текст: вызов функции без ответа на него модели не нужен.
      history.push({ role: "model", parts: [{ text: text || "…" }] });
      if (text) {
        reply.text = text;
        reply.pending = false;
        lastAiText = text;
      }
      else state.messages = state.messages.filter((message) => message !== reply);

      if (ended || last) finish();
      else {
        state.canTalk = true;
        state.status = "yourTurnText";
      }
    }
    catch (error) {
      if (myGeneration !== generation) return;
      fail("connection", String((error as Error)?.message ?? error));
    }
  }

  // «Завершить» и окончание разговора: показать «Разговор окончен».
  function finish() {
    if (state.phase === "idle" || state.phase === "ended" || state.phase === "error") return;
    cleanup();
    state.phase = "ended";
    state.status = "ended";
  }

  function fail(kind: ErrorKind, detail: string) {
    console.warn("dialogs: chat failed", kind, detail);
    cleanup();
    state.phase = "error";
    state.status = "interrupted";
    state.error = kind;
    state.errorDetail = detail;
  }

  // Останавливает ожидание ответа. Сообщения на экране остаются, кроме незаконченного ответа.
  function cleanup() {
    generation++;
    controller?.abort();
    controller = null;
    state.canTalk = false;
    state.messages = state.messages.filter((message) => !message.pending);
  }

  return { state, start, send, finish, cleanup };
}
