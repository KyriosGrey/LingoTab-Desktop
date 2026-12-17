// Исправитель реплик пользователя на странице «Диалоги»: отдельная текстовая модель Gemini
// получает реплику и возвращает исправленный вариант и короткое пояснение. Общий для голоса
// и чата; различается только первая строка инструкции (устная речь или переписка).
import { blockText } from "./prompt";
import { diffWords } from "./diff";
import type { Message } from "./types";
import type { Settings } from "../settings";

export const TEXT_MODEL = "gemini-3.5-flash-lite";

// Что за текст проверяется. В обоих случаях исправляется только грамматика (решение пользователя).
const SOURCE = {
  spoken: "You check the grammar of an English learner's spoken sentence. The text is a speech transcript, so ignore punctuation and capitalization.",
  written: "You check the grammar of an English learner's chat message. Ignore spelling typos, punctuation and capitalization: keep them exactly as typed and do not count them as mistakes.",
};

const RULES = `Fix only clear mistakes: grammar, tense, word choice, word order, missing or extra words. Keep the learner's meaning, words and casual style as much as possible.
If a phrase is already correct (even if it could be said more nicely), leave it exactly as it is. Do not add words for style, do not swap correct words for synonyms.
Use the previous tutor line as context (for example, to see which tense the answer needs).
Reply with JSON only: {"hasErrors": boolean, "corrected": string, "explanation": string}.
"explanation" is one short sentence in {language} about the main mistake (empty string if there are no errors).`;

export function createCorrector(source: keyof typeof SOURCE) {
  // Последняя проверка каждой реплики: ответ от более ранней (реплика потом дописалась) отбрасывается.
  const checkTokens = new Map<number, number>();
  let checkCounter = 0;

  async function check(message: Message, settings: Settings, explainIn: string) {
    const said = message.text.trim();
    const token = ++checkCounter;
    checkTokens.set(message.id, token);
    message.check = { state: "checking" };
    try {
      const response = await fetch(`https://generativelanguage.googleapis.com/v1beta/models/${TEXT_MODEL}:generateContent`, {
        method: "POST",
        headers: { "Content-Type": "application/json", "x-goog-api-key": settings.geminiKey },
        body: JSON.stringify({
          systemInstruction: { parts: [{ text: `${SOURCE[source]}\n${RULES.replace("{language}", explainIn)}` }] },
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

  return { check };
}
