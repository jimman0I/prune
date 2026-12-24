// Proves the Fluent plural messages print exactly what Prune 3.x prints.
//
//   node native/tools/check-plurals.mjs
//
// For the Applications screen's count messages (KEYS) in all 40 languages,
// and for every other message that is a select in any locales/<lang>/prune.ftl,
// this asks 3.x's own i18n code for the text at counts 0 to 120 and 1000,
// 1001, 1234 and 100000 (with `days` at 3.x's RECENT_DAYS, the only value it
// passes), plus, for messages that take `days`, days 0 to 120 and the same
// four at counts 0, 1, 2, 5 and 101. 3.x's lookup is translate() and t() in
// frontend/src/i18n/LanguageContext.jsx (the language's catalog entry, else
// English's, called with the arguments), restated here because that file is
// JSX. Then it runs the Rust bundles over the same cases
// (crates/prune-core/tests/plurals_3x.rs, opt-in, with the cases in
// PRUNE_3X_PLURALS) and fails on any difference. Counts go in as numbers
// (i18n::count), sizes as strings. The only thing set aside in the Rust text
// is Fluent's isolating marks (U+2068, U+2069), which Phase 1 keeps around
// placeables in Arabic, Hebrew and Pashto and 3.x never had.

import { spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const locales = join(repo, 'native', 'crates', 'prune-core', 'locales');
const frontend = join(repo, 'frontend', 'src');
const { CATALOG } = await import(pathToFileURL(join(frontend, 'i18n', 'catalog.js')).href);
const { LANGUAGES } = await import(pathToFileURL(join(frontend, 'i18n', 'languages.js')).href);
const { RECENT_DAYS } = await import(pathToFileURL(join(frontend, 'lib', 'recentPrograms.js')).href);

const KEYS = [
  'app.applicationsSummary',
  'applications.empty.hiddenCount',
  'applications.footer.newInDays',
  'applications.footer.selected',
  'applications.footer.uninstallCount',
];
const NUMERIC = new Set(['count', 'days', 'hours', 'minutes', 'n', 'removed', 'total']);
/** Counts whose parameter has only a letter for a name. */
const NUMERIC_IN = { 'deepCleanV3.protected.banner': ['a'], 'junkFiles.progress': ['entries'], 'dashboard.driveHealth.uncorrectedErrors': ['read', 'write'] };
const TEXT_IN = { 'quarantine.summary.phrase': ['total'], 'quarantine.summary.withLimit': ['total'] };
const isNumeric = (key, name) => (NUMERIC.has(name) && !(TEXT_IN[key] ?? []).includes(name)) || (NUMERIC_IN[key] ?? []).includes(name);
/** True/false parameters (fix-flags.mjs): 3.x is called with a boolean, 4.0
 * with the string "true" or "false"; both values are checked. */
const FLAGS = new Set(['more', 'hasStore', 'sizeKnown', 'atLeast']);
const COUNTS = [...Array.from({ length: 121 }, (_, n) => n), 1000, 1001, 1234, 100000];
const DAYS_AT = [0, 1, 2, 5, 101];
const SIZE = '1.5 GB';

// translate() and t() from LanguageContext.jsx.
const resolve = (node, path) => path.split('.').reduce((current, key) => current?.[key], node);
function t(language, path, ...args) {
  const entry = resolve(CATALOG[language], path) ?? resolve(CATALOG.en, path);
  if (entry === undefined) throw new Error(`No translation for "${path}"`);
  return typeof entry === 'function' ? entry(...args) : entry;
}
const parameters = (fn) => {
  const match = /^\s*\(([^)]*)\)/.exec(fn.toString()) ?? /^\s*([A-Za-z_$][\w$]*)\s*=>/.exec(fn.toString());
  return match[1].split(',').map((p) => p.trim()).filter(Boolean);
};

// Every message that is a select, in any language: the key it came from.
const fromId = (id) => id.replace(/-/g, '.').replace(/_([0-9a-f]+)_/g, (_, hex) => String.fromCodePoint(parseInt(hex, 16)));
const selects = new Set();
for (const lang of readdirSync(locales, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name)) {
  let id = null;
  for (const line of readFileSync(join(locales, lang, 'prune.ftl'), 'utf8').split(/\r?\n/)) {
    const head = /^([A-Za-z][\w-]*) =/.exec(line);
    if (head) id = head[1];
    else if (!/^\s/.test(line)) id = null;
    if (id && /\{[^}]*->\s*$/.test(line)) selects.add(`${lang} ${fromId(id)}`);
  }
}
const keys = [...new Set([...KEYS, ...[...selects].map((s) => s.split(' ')[1])])];

const codes = LANGUAGES.map((l) => l.code);
const cases = [];
for (const key of keys) {
  const names = parameters(resolve(CATALOG.en, key));
  const argsFor = (count, days, flag = 'true') =>
    Object.fromEntries(names.map((n) => [n, n === 'days' ? days : isNumeric(key, n) ? count : FLAGS.has(n) ? flag : SIZE]));
  const flagValues = names.some((n) => FLAGS.has(n)) ? ['true', 'false'] : ['true'];
  for (const lang of codes) {
    for (const flag of flagValues) {
      for (const count of COUNTS) cases.push({ group: 'counts', lang, key, args: argsFor(count, RECENT_DAYS, flag) });
    }
    if (names.includes('days')) {
      for (const count of DAYS_AT) for (const days of COUNTS) cases.push({ group: 'days', lang, key, args: argsFor(count, days) });
    }
  }
}
for (const c of cases) c.expected = String(t(c.lang, c.key, ...Object.entries(c.args).map(([n, v]) => (FLAGS.has(n) ? v === 'true' : v))));
for (const c of cases) for (const [name, value] of Object.entries(c.args)) if (isNumeric(c.key, name) !== (typeof value === 'number')) throw new Error(`${name} is ${typeof value}`);

const dir = mkdtempSync(join(tmpdir(), 'prune-plurals-'));
const file = join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
console.log(`${keys.length} messages x ${codes.length} languages (${selects.size} of them selects); ${cases.length} cases from 3.x`);
const run = spawnSync('cargo', ['test', '-q', '-p', 'prune-core', '--test', 'plurals_3x', '--', '--ignored', '--nocapture'], {
  cwd: join(repo, 'native'),
  env: { ...process.env, PRUNE_3X_PLURALS: file },
  encoding: 'utf8',
  maxBuffer: 64 * 1024 * 1024,
});
rmSync(dir, { recursive: true, force: true });
process.stdout.write(run.stdout);
if (run.status !== 0) process.stderr.write(run.stderr);
process.exit(run.status ?? 1);
