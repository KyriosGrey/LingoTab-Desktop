// Перенесено из расширения (src/composables/words/useWordExamples.ts).
// Примеры использования слова с Tatoeba (tatoeba.org): настоящие предложения
// с переводами, сделанными людьми. Сохранённые примеры лежат в файле
// data\examples-cache.json, его ведёт ядро программы.
import { invoke } from '@tauri-apps/api/core'
import { fetchWithTimeout, isTimeoutError } from '../translate/fetchWithTimeout'

export interface IWordExample {
  text: string
  translation: string
}

const MAX_EXAMPLES = 5
// Asked for more than shown: near-duplicates ("Don't insist!" / "Don't insist.") are dropped.
const REQUEST_LIMIT = 15
// After an error (e.g. "too many requests") Tatoeba is left alone for a while.
const PAUSE_AFTER_ERROR_MS = 10 * 60 * 1000
// Tatoeba usually answers in 2-5 seconds, but on a bad day it takes 15-20. The request is
// allowed to run this long so that a slow answer still gets saved for next time; how long
// the interface keeps waiting for it is decided separately, in WordView.vue.
const REQUEST_TIMEOUT_MS = 30000

// Translation language setting (Google codes) -> Tatoeba's language codes.
// A language missing here simply gets no examples.
const TATOEBA_LANGUAGES: Record<string, string> = {
  'af': 'afr',
  'sq': 'sqi',
  'am': 'amh',
  'ar': 'ara',
  'hy': 'hye',
  'az': 'aze',
  'eu': 'eus',
  'be': 'bel',
  'bn': 'ben',
  'bs': 'bos',
  'bg': 'bul',
  'ca': 'cat',
  'zh-CN': 'cmn',
  'zh-TW': 'cmn',
  'hr': 'hrv',
  'cs': 'ces',
  'da': 'dan',
  'nl': 'nld',
  'eo': 'epo',
  'et': 'est',
  'tl': 'tgl',
  'fi': 'fin',
  'fr': 'fra',
  'gl': 'glg',
  'ka': 'kat',
  'de': 'deu',
  'el': 'ell',
  'iw': 'heb',
  'hi': 'hin',
  'hu': 'hun',
  'is': 'isl',
  'id': 'ind',
  'ga': 'gle',
  'it': 'ita',
  'ja': 'jpn',
  'kk': 'kaz',
  'ko': 'kor',
  'la': 'lat',
  'lv': 'lvs',
  'lt': 'lit',
  'mk': 'mkd',
  'ms': 'zsm',
  'mr': 'mar',
  'mn': 'khk',
  'no': 'nob',
  'fa': 'pes',
  'pl': 'pol',
  'pt': 'por',
  'ro': 'ron',
  'ru': 'rus',
  'sr': 'srp',
  'sk': 'slk',
  'sl': 'slv',
  'es': 'spa',
  'sv': 'swe',
  'ta': 'tam',
  'tt': 'tat',
  'th': 'tha',
  'tr': 'tur',
  'uk': 'ukr',
  'ur': 'urd',
  'uz': 'uzb',
  'vi': 'vie',
  'cy': 'cym',
}

// Пауза после ошибки сервера живёт, пока открыто окно: новое окно попробует снова.
let pausedUntil = 0

// "Don't insist!" and "Don't insist." count as the same sentence.
function normalize(text: string) {
  return text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim()
}

async function fetchExamples(word: string, lang: string): Promise<IWordExample[]> {
  const params = new URLSearchParams({
    'lang': 'eng',
    'q': `=${word}`,
    'trans:lang': lang,
    'sort': 'words',
    'limit': String(REQUEST_LIMIT),
  })
  const response = await fetchWithTimeout(`https://api.tatoeba.org/unstable/sentences?${params}`, REQUEST_TIMEOUT_MS)
  if (!response.ok)
    throw new Error(`Tatoeba responded ${response.status}`)

  const { data } = await response.json()
  const seen = new Set<string>()
  const result: IWordExample[] = []

  for (const sentence of data ?? []) {
    const translation = sentence.translations?.find((t: any) => t.lang === lang && !t.is_unapproved)
    const key = normalize(sentence.text)
    if (sentence.is_unapproved || !translation || seen.has(key))
      continue
    seen.add(key)
    result.push({ text: sentence.text, translation: translation.text })
  }

  // Sorted shortest first; one- and two-word replies ("I insist!") go last.
  const isShort = (e: IWordExample) => e.text.split(/\s+/).length < 3
  return [...result.filter(e => !isShort(e)), ...result.filter(isShort)].slice(0, MAX_EXAMPLES)
}

// Примеры для слова: сначала сохранённые, потом сеть. Никогда не бросает ошибку:
// если примеров нет, язык не поддерживается или сервис недоступен, возвращает пустой список.
export async function getWordExamples(word: string, languageCode: string): Promise<IWordExample[]> {
  const lang = TATOEBA_LANGUAGES[languageCode]
  if (!lang)
    return []

  const cacheKey = `${lang}::${word.trim().toLowerCase()}`
  // «Ничего не найдено» тоже сохраняется (пустым списком), чтобы не спрашивать повторно.
  const cached = await invoke<IWordExample[] | null>('get_cached_examples', { key: cacheKey })
  if (cached)
    return cached

  if (Date.now() < pausedUntil)
    return []

  try {
    const found = await fetchExamples(word, lang)
    invoke('cache_examples', { key: cacheKey, examples: found }).catch(() => {})
    return found
  }
  catch (e) {
    // Not cached, so the word is tried again next time. A slow answer is just skipped;
    // an error from the server pauses all requests.
    if (!isTimeoutError(e))
      pausedUntil = Date.now() + PAUSE_AFTER_ERROR_MS
    return []
  }
}
