// Запуск: node scripts-tense-check.cjs en uk pl de fr es pt ja zh-CN ko hi
// Сверяет перевод справки translations/<code>.json с образцом ru.json:
// та же структура и длины списков, непереводимые поля совпадают, переводимые — непустые
// и не остались русскими (для не-русских языков нет кириллицы, кроме украинского).
const fs = require('fs');
const dir = require('path').join(__dirname, 'src/sentences/tenseCards/translations') + '/';
const ru = JSON.parse(fs.readFileSync(dir + 'ru.json', 'utf8'));
const FIXED = new Set(['type', 'en', 'wrong', 'right']);
for (const code of process.argv.slice(2)) {
  const file = dir + code + '.json';
  if (!fs.existsSync(file)) { console.log(code + ': not yet'); continue; }
  let tr;
  try { tr = JSON.parse(fs.readFileSync(file, 'utf8')); } catch (e) { console.log(code + ': INVALID JSON ' + e.message); continue; }
  const problems = [];
  let translated = 0;
  const walk = (a, b, path, parentKey) => {
    if (Array.isArray(a)) {
      if (!Array.isArray(b) || a.length !== b.length) return problems.push(path + ': array length');
      a.forEach((x, i) => walk(x, b[i], path + '[' + i + ']', parentKey));
    } else if (a && typeof a === 'object') {
      if (!b || typeof b !== 'object') return problems.push(path + ': missing object');
      const ka = Object.keys(a).sort().join(), kb = Object.keys(b).sort().join();
      if (ka !== kb) problems.push(path + ': keys ' + kb + ' vs ' + ka);
      for (const k of Object.keys(a)) walk(a[k], b[k], path + '.' + k, k);
    } else {
      const fixed = FIXED.has(parentKey) || (parentKey === 'title' && /comparison\.(left|right)\.title$/.test(path));
      if (typeof b !== 'string' || !b.trim()) return problems.push(path + ': empty');
      if (fixed) { if (a !== b) problems.push(path + ': must stay unchanged'); return; }
      translated++;
      if (code !== 'uk' && /[а-яё]/i.test(b)) problems.push(path + ': still Cyrillic: ' + b.slice(0, 40));
    }
  };
  walk(ru, tr, code, '');
  console.log(`${code}: translated strings ${translated}, problems ${problems.length}` + (problems.length ? '\n  ' + problems.slice(0, 12).join('\n  ') : ''));
}
