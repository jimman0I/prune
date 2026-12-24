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
//
// `date` is the day 3.x writes with `dateStyle: 'medium'` ("Sep 3, 2026"): its
// form, the word for each month, and how far its year is from ours. A language
// whose calendar is not that (Pashto's) has none.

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

/** The form of a language's medium date, or nothing where one form does not fit
 * every day of four years. */
function mediumDate(code) {
  const format = new Intl.DateTimeFormat(code, { dateStyle: 'medium', timeZone: 'UTC' });
  const parts = (at) => format.formatToParts(at);
  const part = (all, type) => all.find((p) => p.type === type)?.value;
  const day = (y, m, d) => Date.UTC(y, m, d, 12);
  const sample = parts(day(2026, 8, 3));
  if (!/^\d+$/.test(part(sample, 'year') ?? '')) return undefined;
  const years = Number(part(sample, 'year')) - 2026;
  const names = { year: '{y}', month: '{m}', day: part(sample, 'day') === '03' ? '{dd}' : '{d}' };
  // `format` has a plain space where the parts have a narrow one (Russian).
  const form = sample.map((p) => names[p.type] ?? p.value.replace(/[\u00a0\u202f]/g, ' ')).join('');
  const months = Array.from({ length: 12 }, (_, m) => part(parts(day(2026, m, 3)), 'month'));
  for (let at = day(2024, 0, 1); at < day(2028, 0, 1); at += 86_400_000) {
    const on = new Date(at);
    const d = on.getUTCDate();
    const written = form
      .replace('{y}', on.getUTCFullYear() + years)
      .replace('{m}', months[on.getUTCMonth()])
      .replace('{dd}', String(d).padStart(2, '0'))
      .replace('{d}', d);
    if (written !== format.format(at)) return undefined;
  }
  return { form, months, ...(years ? { years } : {}) };
}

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
  const date = mediumDate(code);
  if (date) entry.date = date;
  else console.log(`${code}: no medium date`);
  table[code] = entry;
}
const lines = Object.entries(table).map(([code, entry]) => `  ${JSON.stringify(code)}: ${JSON.stringify(entry)}`);
const file = join(repo, 'native', 'crates', 'prune-core', 'locales', 'relative-time.json');
writeFileSync(file, `{\n${lines.join(',\n')}\n}\n`);
console.log(`${lines.length} languages`);
