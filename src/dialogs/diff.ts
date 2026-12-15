// Сравнение реплики пользователя с исправленным вариантом по словам.
// Под репликой показывается исправленный вариант, в котором подсвечены только новые или
// изменённые слова; удалённые слова не показываются (решение пользователя: без зачёркиваний).
// Слова сравниваются без учёта регистра и знаков препинания: речь распознаётся без них.
export interface DiffPart {
  text: string
  changed: boolean
}

export function diffWords(original: string, corrected: string): { parts: DiffPart[], changed: boolean } {
  const normalize = (word: string) => word.toLowerCase().replace(/[^\p{L}\p{N}']/gu, "");
  const a = original.split(/\s+/).filter(Boolean);
  const b = corrected.split(/\s+/).filter(Boolean);
  const na = a.map(normalize);
  const nb = b.map(normalize);

  // Самая длинная общая последовательность слов: всё, что в неё не вошло, — изменения.
  const dp = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--)
    for (let j = b.length - 1; j >= 0; j--)
      dp[i][j] = na[i] === nb[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);

  const kept = new Set<number>();
  let removed = 0;
  for (let i = 0, j = 0; i < a.length || j < b.length;) {
    if (i < a.length && j < b.length && na[i] === nb[j]) {
      kept.add(j);
      i++;
      j++;
    }
    else if (j < b.length && (i >= a.length || dp[i][j + 1] >= dp[i + 1][j])) {
      j++;
    }
    else {
      if (na[i]) removed++;
      i++;
    }
  }

  let added = 0;
  const parts = b.map((word, j) => {
    const changed = !kept.has(j) && !!nb[j];
    if (changed) added++;
    return { text: word, changed };
  });
  return { parts, changed: added + removed > 0 };
}
