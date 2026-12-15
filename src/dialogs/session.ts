// Голосовой разговор на странице «Диалоги»: соединение с Gemini Live, запись с микрофона,
// воспроизведение ответа и проверка реплик пользователя отдельной текстовой моделью.
// Перенесено из пробной версии (prototypes/voice-dialog в папке расширения), где это проверено
// на настоящих разговорах.
//
// Как идёт разговор:
// - собеседник начинает сам (служебное сообщение "Start the conversation now.");
// - пользователь нажимает кнопку и говорит, нажимает ещё раз — реплика закончена
//   (автоматическое определение речи у Gemini выключено, границы реплики задаёт кнопка);
// - речь пользователя превращается в текст на стороне Google, ошибки в тексте сохраняются;
//   этот текст уходит исправителю, и под репликой появляется исправленный вариант;
// - разговор заканчивает собеседник, вызвав функцию end_conversation (цель достигнута
//   или программа сообщила, что реплика последняя), либо пользователь кнопкой «Завершить».
// Всё, что держит память и звук (соединение, микрофон, звуковые потоки), освобождается в cleanup().
import { reactive } from "vue";
import { buildPrompt, blockText } from "./prompt";
import { diffWords, type DiffPart } from "./diff";
import type { Settings } from "../settings";

const LIVE_MODEL = "models/gemini-4-live";
const CORRECTOR_MODEL = "gemini-3.5-flash-lite";
const LIVE_URL = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";

const END_TOOL = {
  functionDeclarations: [{
    name: "end_conversation",
    description: "Ends the practice session. Call it only right after you have said goodbye to the learner.",
  }],
};
// Модель может вызвать end_conversation, не попрощавшись (в первом тесте: вопрос и сразу конец).
// Тогда программа отдельно просит прощание. Признак — последняя реплика собеседника кончается
// вопросом. Просьба не кладётся в ответ на вызов функции: такой текст модель зачитывала вслух.
const GOODBYE_NOTE = "(Note from the app, not from the learner: the session is over. Say a short goodbye to the learner: one sentence, no question.)";
// Сколько ждать тишины после прощания, сколько ждать начала прощания после отдельной просьбы
// (без просьбы — столько же, сколько тишины) и сколько ждать всего самое большее.
const GOODBYE_QUIET_MS = 2500;
const GOODBYE_START_MS = 6000;
const GOODBYE_MAX_MS = 15000;

const CORRECTOR_PROMPT = `You check the grammar of an English learner's spoken sentence. The text is a speech transcript, so ignore punctuation and capitalization.
Fix only clear mistakes: grammar, tense, word choice, word order, missing or extra words. Keep the learner's meaning, words and casual style as much as possible.
If a phrase is already correct (even if it could be said more nicely), leave it exactly as it is. Do not add words for style, do not swap correct words for synonyms.
Use the previous tutor line as context (for example, to see which tense the answer needs).
Reply with JSON only: {"hasErrors": boolean, "corrected": string, "explanation": string}.
"explanation" is one short sentence in {language} about the main mistake (empty string if there are no errors).`;

export type Phase = "idle" | "connecting" | "active" | "ending" | "ended" | "error";
export type Status = "connecting" | "aiStarts" | "yourTurn" | "recording" | "thinking" | "speaking" | "goodbye" | "ended" | "interrupted";
export type ErrorKind = "mic" | "limit" | "key" | "connection";

export interface Check {
  state: "checking" | "ok" | "fixed" | "failed"
  parts?: DiffPart[]
  explanation?: string
}

export interface Message {
  id: number
  role: "ai" | "user"
  text: string
  // Реплика ещё пишется: «говорите…» у пользователя, пустое облачко у собеседника.
  pending: boolean
  check?: Check
  // Реплика собеседника перед этой (контекст для исправителя).
  previousAi?: string
}

export function createSession() {
  const state = reactive({
    phase: "idle" as Phase,
    status: "connecting" as Status,
    error: undefined as ErrorKind | undefined,
    errorDetail: "",
    messages: [] as Message[],
    turns: 0,
    maxTurns: 8,
    recording: false,
    // Можно нажать кнопку микрофона: собеседник подключился и разговор не заканчивается.
    canTalk: false,
  });

  let settings: Settings;
  let ws: WebSocket | null = null;
  let micStream: MediaStream | null = null;
  let micCtx: AudioContext | null = null;
  let playCtx: AudioContext | null = null;
  let sendBuf: Float32Array[] = [];
  let sendLen = 0;
  let playing: AudioBufferSourceNode[] = [];
  let nextPlayTime = 0;
  let userMsg: Message | null = null;
  let aiMsg: Message | null = null;
  let lastAiText = "";
  let checkTimer: number | undefined;
  let messageQueue = Promise.resolve();
  let lastTurn = false;
  // Когда собеседник в последний раз что-то говорил: по этому видно, что прощание закончилось.
  let lastSpeechAt = 0;
  // Когда началось прощание и просили ли уже попрощаться отдельно.
  let endRequestedAt = 0;
  let goodbyeNudged = false;
  let awaitingFinalReply = false;
  let nextId = 1;
  // Номер разговора: ответы, пришедшие от прошлого (закрытого) разговора, отбрасываются.
  let generation = 0;

  function addMessage(role: Message["role"], text: string, pending: boolean): Message {
    state.messages.push({ id: nextId++, role, text, pending });
    // Возвращается реактивная копия из массива, чтобы изменения сразу попадали на экран.
    return state.messages[state.messages.length - 1];
  }

  async function start(current: Settings, topic: string, explanationLanguage: string) {
    settings = current;
    explainIn = explanationLanguage;
    const myGeneration = ++generation;
    Object.assign(state, {
      phase: "connecting", status: "connecting", error: undefined, errorDetail: "",
      messages: [], turns: 0, maxTurns: current.dialogMaxTurns, recording: false, canTalk: false,
    });

    // Сначала микрофон: сервер закрывает соединение, если в нём долго тихо.
    try {
      micStream = await navigator.mediaDevices.getUserMedia({
        audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true },
      });
      micCtx = new AudioContext({ sampleRate: 16000 });
      await micCtx.audioWorklet.addModule("/mic-worklet.js");
      const recorder = new AudioWorkletNode(micCtx, "mic-recorder");
      // Запись идёт через беззвучный выход: без подключения к выходу звук не обрабатывается.
      const mute = micCtx.createGain();
      mute.gain.value = 0;
      micCtx.createMediaStreamSource(micStream).connect(recorder).connect(mute).connect(micCtx.destination);
      recorder.port.onmessage = (event) => {
        if (state.recording) pushAudio(event.data);
      };
      playCtx = new AudioContext({ sampleRate: 24000 });
    }
    catch (error) {
      fail("mic", String((error as Error)?.message ?? error));
      return;
    }
    if (myGeneration !== generation) return;

    ws = new WebSocket(`${LIVE_URL}?key=${encodeURIComponent(current.geminiKey)}`);
    ws.onopen = () => send({
      setup: {
        model: LIVE_MODEL,
        generationConfig: {
          responseModalities: ["AUDIO"],
          speechConfig: { voiceConfig: { prebuiltVoiceConfig: { voiceName: current.dialogVoice } } },
        },
        systemInstruction: { parts: [{ text: buildPrompt(current, topic) }] },
        inputAudioTranscription: {},
        outputAudioTranscription: {},
        realtimeInputConfig: { automaticActivityDetection: { disabled: true } },
        tools: [END_TOOL],
      },
    });
    ws.onmessage = (event) => {
      messageQueue = messageQueue.then(() => handle(event.data)).catch(console.error);
    };
    ws.onclose = (event) => {
      if (myGeneration !== generation || !ws) return;
      // Причину закрытия Google пишет текстом; по нему отличаем лимит и неверный ключ от обрыва.
      const reason = `${event.code}${event.reason ? `: ${event.reason}` : ""}`;
      const kind: ErrorKind = /quota|exhausted|rate/i.test(event.reason) ? "limit"
        : /api key|permission|unauth/i.test(event.reason) ? "key" : "connection";
      fail(kind, reason);
    };
  }

  function send(message: unknown) {
    if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify(message));
  }

  async function handle(raw: string | Blob) {
    const message = JSON.parse(raw instanceof Blob ? await raw.text() : raw);
    if (message.usageMetadata) console.debug("dialogs: usage", message.usageMetadata);

    if (message.setupComplete) {
      state.phase = "active";
      state.status = "aiStarts";
      state.canTalk = true;
      send({ clientContent: { turns: [{ role: "user", parts: [{ text: "Start the conversation now." }] }], turnComplete: true } });
    }

    const calls = message.toolCall?.functionCalls as { id: string, name: string }[] | undefined;
    if (calls) {
      send({ toolResponse: { functionResponses: calls.map((call) => ({ id: call.id, name: call.name, response: { ok: true } })) } });
      if (calls.some((call) => call.name === "end_conversation")) requestEnd();
    }

    const content = message.serverContent;
    if (!content) return;

    if (content.inputTranscription?.text && userMsg) {
      userMsg.text = (userMsg.pending ? "" : userMsg.text) + content.inputTranscription.text;
      userMsg.pending = false;
      if (!state.recording) scheduleCheck();
    }
    if (content.modelTurn?.parts || content.outputTranscription?.text) lastSpeechAt = Date.now();
    if (content.modelTurn?.parts) {
      for (const part of content.modelTurn.parts)
        if (part.inlineData?.data) playPcm(part.inlineData.data);
      if (!state.recording && state.phase === "active") state.status = "speaking";
    }
    if (content.outputTranscription?.text) {
      if (!aiMsg) aiMsg = addMessage("ai", "", true);
      aiMsg.text += content.outputTranscription.text;
      aiMsg.pending = false;
    }
    if (content.interrupted) stopPlayback();
    if (content.turnComplete) {
      if (aiMsg) lastAiText = aiMsg.text.trim();
      aiMsg = null;
      if (userMsg?.pending && !state.recording) userMsg.text = "…";
      // Ответ на последнюю реплику получен — модель о лимите не знает, прощание просим всегда.
      if (awaitingFinalReply) requestEnd(true);
      else if (state.phase === "ending") nudgeGoodbyeIfNeeded();
      else if (!state.recording && state.phase === "active") state.status = "yourTurn";
    }
  }

  function startTalking() {
    if (!state.canTalk || state.recording) return;
    stopPlayback();
    if (aiMsg) {
      lastAiText = aiMsg.text.trim();
      aiMsg = null;
    }
    state.recording = true;
    sendBuf = [];
    sendLen = 0;
    send({ realtimeInput: { activityStart: {} } });
    userMsg = addMessage("user", "", true);
    userMsg.previousAi = lastAiText;
    state.turns++;
    // О последней реплике модели не сообщается заранее: текст, отправленный во время записи,
    // она принимала за законченную реплику и сразу отвечала, а микрофон ловил этот ответ
    // (тест 15.12). Прощание программа попросит после ответа на эту реплику.
    lastTurn = state.turns >= state.maxTurns;
    state.status = "recording";
  }

  function stopTalking() {
    if (!state.recording) return;
    state.recording = false;
    flushAudio();
    send({ realtimeInput: { activityEnd: {} } });
    state.status = "thinking";
    if (lastTurn) {
      awaitingFinalReply = true;
      state.canTalk = false;
    }
    if (userMsg && !userMsg.pending) scheduleCheck();
  }

  // Реплика проверяется, когда её текст перестал дописываться.
  function scheduleCheck() {
    clearTimeout(checkTimer);
    const message = userMsg;
    checkTimer = window.setTimeout(() => {
      if (message && message.text.trim()) checkLine(message);
    }, 900);
  }

  let explainIn = "Russian";
  // Последняя проверка каждой реплики: ответ от более ранней (реплика потом дописалась) отбрасывается.
  const checkTokens = new Map<number, number>();
  let checkCounter = 0;

  async function checkLine(message: Message) {
    const said = message.text.trim();
    const token = ++checkCounter;
    checkTokens.set(message.id, token);
    message.check = { state: "checking" };
    try {
      const response = await fetch(`https://generativelanguage.googleapis.com/v1beta/models/${CORRECTOR_MODEL}:generateContent`, {
        method: "POST",
        headers: { "Content-Type": "application/json", "x-goog-api-key": settings.geminiKey },
        body: JSON.stringify({
          systemInstruction: { parts: [{ text: CORRECTOR_PROMPT.replace("{language}", explainIn) }] },
          contents: [{
            role: "user",
            parts: [{ text: JSON.stringify({
              learnerLevel: blockText(settings, "level"),
              grammarFocus: blockText(settings, "grammar"),
              previousTutorLine: message.previousAi ?? "",
              learnerSaid: said,
            }) }],
          }],
          generationConfig: { responseMimeType: "application/json", temperature: 0 },
        }),
      });
      const data = await response.json();
      if (data.usageMetadata) console.debug("dialogs: corrector usage", data.usageMetadata);
      if (!response.ok) throw new Error(data.error?.message ?? String(response.status));
      if (checkTokens.get(message.id) !== token) return;
      const result = JSON.parse(data.candidates[0].content.parts[0].text);
      const diff = diffWords(said, result.corrected || said);
      message.check = result.hasErrors && diff.changed
        ? { state: "fixed", parts: diff.parts, explanation: result.explanation || "" }
        : { state: "ok" };
    }
    catch (error) {
      console.warn("dialogs: check failed", error);
      if (checkTokens.get(message.id) === token) message.check = { state: "failed" };
    }
  }

  // ---------- окончание ----------
  function requestEnd(forceGoodbye = false) {
    if (state.phase !== "active") return;
    state.phase = "ending";
    state.canTalk = false;
    state.status = "goodbye";
    endRequestedAt = Date.now();
    goodbyeNudged = false;
    // Реплика уже закончилась — проверить сразу; иначе проверка будет в конце реплики.
    if (!aiMsg) nudgeGoodbyeIfNeeded(forceGoodbye);
    waitAndFinish(generation);
  }

  function nudgeGoodbyeIfNeeded(force = false) {
    if (goodbyeNudged || (!force && !lastAiText.endsWith("?"))) return;
    goodbyeNudged = true;
    endRequestedAt = Date.now();
    send({ clientContent: { turns: [{ role: "user", parts: [{ text: GOODBYE_NOTE }] }], turnComplete: true } });
  }

  // Ждёт, пока собеседник договорит прощание (звук доиграл и он какое-то время молчит),
  // и закрывает разговор. Если прощание затянулось или не пришло — закрывает по времени.
  function waitAndFinish(myGeneration: number) {
    if (myGeneration !== generation) return;
    const requestedAt = endRequestedAt;
    const now = Date.now();
    const spokeSinceRequest = lastSpeechAt >= requestedAt;
    const stillTalking = playing.length > 0
      || (spokeSinceRequest ? now - lastSpeechAt < GOODBYE_QUIET_MS
        : now - requestedAt < (goodbyeNudged ? GOODBYE_START_MS : GOODBYE_QUIET_MS));
    if (stillTalking && now - requestedAt < GOODBYE_MAX_MS) {
      window.setTimeout(() => waitAndFinish(myGeneration), 300);
      return;
    }
    finish();
  }

  // «Завершить» и окончание разговора: закрыть соединение, показать «Разговор окончен».
  function finish() {
    if (state.phase === "idle" || state.phase === "ended" || state.phase === "error") return;
    cleanup();
    state.phase = "ended";
    state.status = "ended";
  }

  function fail(kind: ErrorKind, detail: string) {
    console.warn("dialogs: session failed", kind, detail);
    cleanup();
    state.phase = "error";
    state.status = "interrupted";
    state.error = kind;
    state.errorDetail = detail;
  }

  // ---------- звук с микрофона: Float32 → PCM16 base64, кусками по ~100 мс ----------
  function pushAudio(chunk: Float32Array) {
    sendBuf.push(chunk);
    sendLen += chunk.length;
    if (sendLen >= 1600) flushAudio();
  }

  function flushAudio() {
    if (!sendLen) return;
    const pcm = new Int16Array(sendLen);
    let offset = 0;
    for (const chunk of sendBuf)
      for (let i = 0; i < chunk.length; i++) {
        const sample = Math.max(-1, Math.min(1, chunk[i]));
        pcm[offset++] = sample < 0 ? sample * 0x8000 : sample * 0x7FFF;
      }
    sendBuf = [];
    sendLen = 0;
    send({ realtimeInput: { audio: { data: toBase64(new Uint8Array(pcm.buffer)), mimeType: "audio/pcm;rate=16000" } } });
  }

  // ---------- голос собеседника: PCM16 24 кГц, кусочки встают в очередь ----------
  function playPcm(base64: string) {
    // Пока пользователь говорит, голос собеседника не играет: иначе микрофон подхватит его
    // и он попадёт в распознанную реплику пользователя.
    if (!playCtx || state.recording) return;
    const binary = atob(base64);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
    const pcm = new Int16Array(bytes.buffer, 0, bytes.length >> 1);
    const buffer = playCtx.createBuffer(1, pcm.length, 24000);
    const channel = buffer.getChannelData(0);
    for (let i = 0; i < pcm.length; i++) channel[i] = pcm[i] / 0x8000;
    const source = playCtx.createBufferSource();
    source.buffer = buffer;
    source.connect(playCtx.destination);
    nextPlayTime = Math.max(nextPlayTime, playCtx.currentTime);
    source.start(nextPlayTime);
    nextPlayTime += buffer.duration;
    playing.push(source);
    source.onended = () => (playing = playing.filter((item) => item !== source));
  }

  function stopPlayback() {
    for (const source of playing) {
      try {
        source.stop();
      }
      catch { /* уже остановлен */ }
    }
    playing = [];
    nextPlayTime = 0;
  }

  // Закрывает соединение и освобождает микрофон и звук. Сообщения на экране остаются.
  function cleanup() {
    generation++;
    const socket = ws;
    ws = null;
    try {
      socket?.close();
    }
    catch { /* уже закрыто */ }
    clearTimeout(checkTimer);
    stopPlayback();
    micStream?.getTracks().forEach((track) => track.stop());
    micCtx?.close();
    playCtx?.close();
    micStream = micCtx = playCtx = null;
    userMsg = aiMsg = null;
    lastAiText = "";
    lastTurn = awaitingFinalReply = false;
    state.recording = false;
    state.canTalk = false;
    // Незаконченная реплика пользователя без текста не нужна.
    state.messages = state.messages.filter((message) => !(message.role === "user" && message.pending));
  }

  return { state, start, startTalking, stopTalking, finish, cleanup };
}

function toBase64(bytes: Uint8Array) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000)
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}
