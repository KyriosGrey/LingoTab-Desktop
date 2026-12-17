// Общие типы голосового разговора (session.ts) и чата (chatSession.ts): экран DialogChat.vue
// показывает оба по одному и тому же состоянию.
import type { DiffPart } from "./diff";

export type Phase = "idle" | "connecting" | "active" | "ending" | "ended" | "error";
// Ключи dialogs.status.*: часть только у голоса (recording, speaking), часть только у чата (yourTurnText, typing).
export type Status = "connecting" | "aiStarts" | "yourTurn" | "yourTurnText" | "recording" | "thinking" | "speaking" | "typing" | "goodbye" | "ended" | "interrupted";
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
  // Реплика ещё пишется: «говорите…» у пользователя, «…» у собеседника.
  pending: boolean
  check?: Check
  // Реплика собеседника перед этой (контекст для исправителя).
  previousAi?: string
}
