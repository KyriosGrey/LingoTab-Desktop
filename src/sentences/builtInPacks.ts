// Встроенный набор предложений для языка перевода. Перенесено из расширения
// (data/smartSentences/builtInPacks.ts). Для языка без своего варианта берётся русский.
//
// Каждый вариант подгружается отдельно, по требованию: все десять вместе весят около 800 КБ,
// а нужен всегда только один.
import type { Pack } from './packValidator'

const DEFAULT_LANGUAGE_CODE = 'ru'

const packLoaders: Record<string, () => Promise<{ builtInPack: Pack }>> = {
  'ru': () => import('./builtInPack'),
  'ar': () => import('./builtInPack.ar'),
  'de': () => import('./builtInPack.de'),
  'es': () => import('./builtInPack.es'),
  'fr': () => import('./builtInPack.fr'),
  'hi': () => import('./builtInPack.hi'),
  'ja': () => import('./builtInPack.ja'),
  'pl': () => import('./builtInPack.pl'),
  'uk': () => import('./builtInPack.uk'),
  'zh-CN': () => import('./builtInPack.zh-CN'),
}

// Есть ли у языка свой вариант встроенного набора (иначе показывается русский).
export function hasBuiltInPackFor(languageCode: string) {
  return languageCode in packLoaders
}

export async function getBuiltInPackForLanguage(languageCode?: string): Promise<Pack> {
  const loader = packLoaders[languageCode ?? ''] ?? packLoaders[DEFAULT_LANGUAGE_CODE]
  const { builtInPack } = await loader()
  return builtInPack
}
