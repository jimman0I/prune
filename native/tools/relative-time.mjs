// Writes crates/prune-core/locales/relative-time.json: how each language says
// "5 minutes ago", as Prune 3.x says it.
//
//   node native/tools/relative-time.mjs
//
// 3.x asks the browser engine (Intl.RelativeTimeFormat with numeric: 'auto', in
// frontend/src/lib/formatRelativeTime.js), and Windows has nothing like it. The
// numbers it is ever asked for are few (1 to 59 minutes, 1 to 23 hours, 1 to 6
// days), so every answer is asked for here and stored: a form per wording with
// `{n}` for the number, and which numbers take it. The most common form comes
// last and has no numbers. English is 3.x's own wording, not the engine's.

import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const load = (...path) => import(pathToFileURL(join(repo, 'frontend', 'src', ...path)).href);
const { LANGUAGES } = await load('i18n', 'languages.js');
const { formatRelativeTime } = await load('lib', 'formatRelativeTime.js');

const UNITS = { minute: [60_000, 59], hour: [3_600_000, 23], day: [86_400_000, 6] };
const now = Date.now();
Date.now = () => now;

const table = {};
for (const { code } of LANGUAGES) {
  const says = (ms) => formatRelativeTime(now - ms, code);
  // Pashto's engine text has Pashto's own digits.
  const digits = new Intl.NumberFormat(code, { useGrouping: false });
  const own = code !== 'en' && digits.format(1) !== '1';
  const entry = { now: says(0) };
  if (own) entry.digits = Array.from({ length: 10 }, (_, d) => digits.format(d)).join('');
  for (const [unit, [ms, most]] of Object.entries(UNITS)) {
    const forms = new Map();
    for (let n = 1; n <= most; n++) {
      const text = says(n * ms);
      const at = text.indexOf(own ? digits.format(n) : String(n));
      const written = own ? digits.format(n) : String(n);
      const form = at < 0 ? text : `${text.slice(0, at)}{n}${text.slice(at + written.length)}`;
      forms.set(form, [...(forms.get(form) ?? []), n]);
    }
    const sorted = [...forms].sort((a, b) => a[1].length - b[1].length);
    entry[unit] = sorted.map(([form, numbers], i) => (i === sorted.length - 1 ? [form, []] : [form, numbers]));
  }
  table[code] = entry;
}
const lines = Object.entries(table).map(([code, entry]) => `  ${JSON.stringify(code)}: ${JSON.stringify(entry)}`);
const file = join(repo, 'native', 'crates', 'prune-core', 'locales', 'relative-time.json');
writeFileSync(file, `{\n${lines.join(',\n')}\n}\n`);
console.log(`${lines.length} languages`);
