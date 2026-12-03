// Делит предложение на куски, чтобы выделить в нём изучаемое слово (страница слова: примеры
// Tatoeba, свои примеры и примеры к значениям). Ищется слово целиком и с обычными окончаниями:
// harvest → harvests, harvested, harvesting; make → making; study → studies; stop → stopped.
// Неправильные формы (go → went) не находятся — такое предложение просто остаётся без выделения:
// лучше ничего не выделить, чем выделить не то. Фраза из нескольких слов ищется только целиком.

export interface TextPart {
  text: string
  hit: boolean
}

const ENDINGS = "s|es|ed|d|ing|er|ers|est|ly";

function escape(text: string) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function wordPattern(word: string) {
  const w = escape(word.toLowerCase());
  if (/\s/.test(word)) return w;
  const variants = [`${w}(?:${ENDINGS})?`];
  // make → making, maker; love → loved
  if (w.endsWith("e")) variants.push(`${w.slice(0, -1)}(?:ing|ed|er|ers|est)`);
  // study → studies, studied; happy → happier
  if (/[^aeiou]y$/.test(w)) variants.push(`${w.slice(0, -1)}i(?:es|ed|er|ers|est|ly)`);
  // stop → stopped, stopping; big → bigger
  if (/[^aeiou][aeiou][bdgklmnprt]$/.test(w)) variants.push(`${w}${w.slice(-1)}(?:ed|ing|er|ers|est)`);
  return `(?:${variants.join("|")})`;
}

export function highlightWord(sentence: string, word: string): TextPart[] {
  if (!word.trim()) return [{ text: sentence, hit: false }];
  // Слово ищется только целиком: "art" не найдётся внутри "article". "harvest's" выделится как "harvest".
  const pattern = new RegExp(`(?<![\\p{L}'])${wordPattern(word.trim())}(?![\\p{L}])`, "giu");
  const parts: TextPart[] = [];
  let last = 0;
  for (const match of sentence.matchAll(pattern)) {
    const start = match.index ?? 0;
    if (start > last) parts.push({ text: sentence.slice(last, start), hit: false });
    parts.push({ text: match[0], hit: true });
    last = start + match[0].length;
  }
  if (last < sentence.length) parts.push({ text: sentence.slice(last), hit: false });
  return parts;
}
