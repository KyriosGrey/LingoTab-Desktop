// Промт собеседника на странице «Диалоги» — голосового («Разговор») и текстового («Чат»).
// Промт собирается из блоков, которые пользователь правит в «Настройках» диалога, и служебной
// части с правилами поведения. Блоки общие, служебная часть у голоса и чата своя. Тексты блоков по умолчанию берутся из словаря интерфейса, поэтому
// неизменённый блок следует за языком интерфейса; изменённый хранится в settings.dialogPrompt.
import { t, type MessageKey } from "../i18n";
import type { Settings } from "../settings";

export type BlockKey = "topics" | "goal" | "partner" | "level" | "grammar" | "words" | "service" | "chatService";
export type ServiceKey = "service" | "chatService";

// Функция, которой собеседник заканчивает разговор (и голосом, и в чате).
export const END_TOOL = {
  functionDeclarations: [{
    name: "end_conversation",
    description: "Ends the practice session. Call it only right after you have said goodbye to the learner.",
  }],
};

// Как блок называется в промте для модели. У тем своего заголовка нет: модель получает
// не весь список, а одну тему, выбранную программой.
const BLOCK_TITLES: Partial<Record<BlockKey, string>> = {
  goal: "Conversation goal for the learner",
  partner: "Partner character and help language",
  level: "Learner's level",
  grammar: "Grammar focus",
  words: "Desired words",
};

// Служебная часть одна для всех языков: это инструкция для модели, а не текст интерфейса.
export const SERVICE_DEFAULT = `You are an English conversation partner in a short spoken practice session (about 3 minutes).
- Keep every reply short: 1–3 sentences. Speak naturally.
- NEVER correct the learner's mistakes out loud and never mention their errors. Corrections are shown on screen separately. Just continue the conversation.
- Do not end every reply with a question. Mix questions with reactions, comments and short stories of your own.
- Never repeat the same phrase or question. Talk about yourself, react and lead the conversation like a real person; don't just wait for the learner's questions.
- If a grammar focus is given, naturally create situations where the learner needs that structure, and use it yourself now and then.
- If desired words are given, try to bring them into the conversation naturally; don't force them.
- If the learner speaks their native language or asks for help, help briefly as described in the partner settings, then return to English.
- If a conversation goal is given, steer the conversation so the learner can reach it. When the learner has reached the goal, praise them in one sentence, say goodbye, and then call the end_conversation function.
- When the app tells you the session is over, say goodbye in one or two sentences, and then call end_conversation.
- Never say the name of the function out loud.
- Never call end_conversation before you have said goodbye. Say goodbye in a separate reply that contains no question, and only then call end_conversation.
- When the session starts, greet the learner and open the topic yourself (mention the goal if there is one).`;

// Служебная часть чата: те же правила, но для переписки.
export const CHAT_SERVICE_DEFAULT = `You are an English conversation partner in a short written chat practice session.
- Keep every message short: 1–3 sentences, like in a real chat. Write naturally and casually. Plain text only, no Markdown formatting.
- NEVER correct the learner's mistakes and never mention their errors. Corrections are shown on screen separately. Just continue the conversation.
- Do not end every message with a question. Mix questions with reactions, comments and short stories of your own.
- Never repeat the same phrase or question. Talk about yourself, react and lead the conversation like a real person; don't just wait for the learner's questions.
- If a grammar focus is given, naturally create situations where the learner needs that structure, and use it yourself now and then.
- If desired words are given, try to bring them into the conversation naturally; don't force them.
- If the learner writes in their native language or asks for help, help briefly as described in the partner settings, then return to English.
- If a conversation goal is given, steer the conversation so the learner can reach it. When the learner has reached the goal, praise them in one sentence, say goodbye, and then call the end_conversation function.
- When the app tells you the session is over, say goodbye in one or two sentences, and then call end_conversation.
- Never write the name of the function in your message.
- When the session starts, greet the learner and open the topic yourself (mention the goal if there is one).`;

const DEFAULT_KEYS: Record<Exclude<BlockKey, ServiceKey>, MessageKey> = {
  topics: "dialogs.default.topics",
  goal: "dialogs.default.goal",
  partner: "dialogs.default.partner",
  level: "dialogs.default.level",
  grammar: "dialogs.default.grammar",
  words: "dialogs.default.words",
};

export function blockDefault(key: BlockKey): string {
  if (key === "service") return SERVICE_DEFAULT;
  if (key === "chatService") return CHAT_SERVICE_DEFAULT;
  return t(DEFAULT_KEYS[key]);
}

export function blockText(settings: Settings, key: BlockKey): string {
  return settings.dialogPrompt[key] ?? blockDefault(key);
}

export function topicList(settings: Settings): string[] {
  return blockText(settings, "topics").split("\n").map((line) => line.trim()).filter(Boolean);
}

// Случайная тема из списка; тема прошлого разговора подряд не выпадает, если есть из чего выбрать.
export function pickTopic(settings: Settings): string {
  const topics = topicList(settings);
  const choices = topics.length > 1 ? topics.filter((topic) => topic !== settings.dialogLastTopic) : topics;
  return choices[Math.floor(Math.random() * choices.length)] ?? "";
}

export function buildPrompt(settings: Settings, topic: string, service: ServiceKey): string {
  const parts = [blockText(settings, service).trim()];
  if (topic) parts.push(`Topic / situation: ${topic}`);
  for (const [key, title] of Object.entries(BLOCK_TITLES) as [BlockKey, string][]) {
    const value = blockText(settings, key).trim();
    if (value) parts.push(`${title}: ${value}`);
  }
  return parts.join("\n\n");
}
