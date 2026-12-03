// Запуск: node scripts-tense-extract.cjs. Пересоздаёт translations/ru.json — образец для переводов.
// Достаёт темы справки из src/sentences/tenseCards/*.ts в один JSON-образец (русский).
// TextLike ({ text, trRu }) превращается в обычную строку; структура TenseCardSet сохраняется.
const fs = require('fs');
const path = require('path');
const ts = require(require('path').join(__dirname, 'node_modules/typescript'));
const dir = require('path').join(__dirname, 'src/sentences/tenseCards') + '/';
const tmp = require('path').join(require('os').tmpdir(), 'lingotab-tense-js') + '/';
fs.mkdirSync(tmp, { recursive: true });
for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.ts'))) {
  const out = ts.transpileModule(fs.readFileSync(dir + f, 'utf8'), { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2020 } });
  fs.writeFileSync(tmp + f.replace(/\.ts$/, '.js'), out.outputText);
}
const { tenseCardsMap } = require(tmp + 'index.js');
const plain = (v) => (v && typeof v === 'object' && 'text' in v ? v.text : v);
const conv = (set) => ({
  explain: {
    type: 'explain',
    title: plain(set.explain.title),
    description: plain(set.explain.description),
    focusNote: plain(set.explain.focusNote),
    formula: set.explain.formula,
    examples: set.explain.examples.map((e) => ({ en: e.en, ...(e.ru ? { ru: plain(e.ru) } : {}) })),
  },
  mistakes: {
    type: 'mistakes',
    mistakes: set.mistakes.mistakes.map((m) => ({ title: plain(m.title), wrong: m.wrong, right: m.right, note: plain(m.note) })),
  },
  whenToUse: {
    type: 'whenToUse',
    title: plain(set.whenToUse.title),
    triggers: set.whenToUse.triggers.map((t) => ({ text: plain(t.text) })),
    comparison: Object.fromEntries(['left', 'right'].map((side) => {
      const c = set.whenToUse.comparison[side];
      return [side, { title: c.title, examples: c.examples.map((e) => ({ en: e.en, ...(e.ru ? { ru: plain(e.ru) } : {}) })), ...(c.note ? { note: plain(c.note) } : {}) }];
    })),
  },
});
const result = Object.fromEntries(Object.entries(tenseCardsMap).map(([k, v]) => [k, conv(v)]));
const outDir = dir + 'translations/';
fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(outDir + 'ru.json', JSON.stringify(result, null, 2) + '\n');
const count = JSON.stringify(result).length;
console.log('topics', Object.keys(result).length, 'chars', count);
