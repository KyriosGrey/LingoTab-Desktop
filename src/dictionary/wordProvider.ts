// Перенесено из расширения (src/composables/words/wordProvider.ts); источник
// передаётся параметром, потому что настройки здесь хранит ядро программы.
import type { IWordDefinition } from './wordEntry'
import { invoke } from '@tauri-apps/api/core'
import { fetchWordFromDictionaryApiDev } from './dictionaryApiDevProvider'
import { fetchWordFromWiktionary } from './wiktionaryProvider'

export type DictionarySource = 'auto' | 'dictionaryapi' | 'wiktionary'

// Сначала сохранённая статья, и только если её нет — запрос к словарям. Удачный ответ
// сохраняется, поэтому слово, открытое один раз, дальше работает без интернета.
export async function loadWordEntry(word: string, source: DictionarySource): Promise<IWordDefinition[]> {
  const key = word.trim().toLowerCase()

  const cached = await invoke<string | null>('get_cached_definition', { word: key })
  if (cached) {
    try {
      const entries = JSON.parse(cached) as IWordDefinition[]
      if (Array.isArray(entries) && entries.length)
        return entries
    }
    catch {
      // Испорченный файл считаем отсутствующим: статья загрузится заново и перезапишет его.
    }
  }

  const entries = await fetchWordEntry(key, source)
  if (entries.length)
    invoke('cache_definition', { word: key, text: JSON.stringify(entries) }).catch(() => {})
  return entries
}

async function fetchWordEntry(word: string, source: DictionarySource): Promise<IWordDefinition[]> {
  if (source === 'dictionaryapi')
    return fetchWordFromDictionaryApiDev(word)

  if (source === 'wiktionary')
    return fetchWordFromWiktionary(word)

  // 'auto' (default): Wiktionary is the primary source (more stable in practice than
  // dictionaryapi.dev); if it fails for any reason, dictionaryapi.dev is tried
  // silently as a fallback before giving up, so a transient outage on one service
  // doesn't look like "word not found".
  try {
    return await fetchWordFromWiktionary(word)
  }
  catch (primaryError) {
    try {
      return await fetchWordFromDictionaryApiDev(word)
    }
    catch {
      throw primaryError
    }
  }
}
