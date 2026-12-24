// Rewrites flagged count messages as Fluent selects that give, for every
// count, exactly the text Prune 3.x gives.
//
//   node native/tools/fix-plurals.mjs <key> [<key> ...] [--dry-run]
//
// convert-catalog.mjs flags a 3.x function that chose its words by the value
// of a parameter (`${count} program${count === 1 ? '' : 's'}`) and writes it
// as one pattern under "# needs-review". 3.x has no plural rule of its own:
// each language's function is its rule (`count === 1`, Czech `count < 5`,
// Polish's `m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14)`, Romanian's
// `count % 100 >= 1 && count % 100 < 20` for when "de" is dropped), called by
// `t(path, ...args)` in frontend/src/i18n/LanguageContext.jsx. 4.0 must print
// what that function prints, so this treats the function as a black box and
// derives a select from what it returns, mechanically, nothing retyped:
//
//   - The numeric parameters (NUMERIC: the ones 4.0 passes through
//     prune_core::i18n::count) are classified one at a time over SAMPLE: two
//     values are in one class when the output, with the value's own digits
//     put back as `{ $name }`, is the same. The other parameters get sentinel
//     strings, which become `{ $name }`.
//   - The classes are written as a select on `$name`, using the language's
//     plural categories where they agree with 3.x, and an exact-number
//     variant (`[0]`) for each whole number below 100 where they don't. The
//     categories are the ones Fluent applies in Rust (intl_pluralrules, CLDR
//     37), asked of Rust itself (CATEGORIES), not Node's newer ones. Variants
//     with the default's words are left out, so a category with no words of
//     its own (Hebrew `many` for 20, 30, ...) changes nothing.
//   - Where 3.x's rule differs from the categories at numbers without end
//     (Romanian: 3.x drops "de" when the last two digits are 1 to 19, as at
//     101 or 119, and Fluent's `other` is everything from 20 up), the select
//     is on `MOD($name, 100)`, the last two digits (a function i18n.rs
//     registers), with the numbers below 100 that differ as exact variants
//     around it.
//   - A second numeric parameter (`days`) is a select nested in each variant.
//   - A true/false parameter (FLAGS) is a select around all of that, on the
//     string "true" or "false", as fix-flags.mjs writes for a message with
//     nothing to count.
//
// Every result is then rendered here for every combination in SAMPLE and
// compared with 3.x's function; any difference is an error and nothing is
// written. native/tools/check-plurals.mjs is the proof against the real
// Rust bundles.

import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const locales = join(repo, 'native', 'crates', 'prune-core', 'locales');
const { CATALOG } = await import(pathToFileURL(join(repo, 'frontend', 'src', 'i18n', 'catalog.js')).href);

const args = process.argv.slice(2);
const dryRun = args.includes('--dry-run');
const keys = args.filter((a) => !a.startsWith('--'));
if (keys.length === 0) {
  console.error('usage: fix-plurals.mjs <key> [<key> ...] [--dry-run]');
  process.exit(2);
}

/** Parameters 4.0 passes as numbers (`i18n::count`). Every other parameter
 * is a string (a size, a name), passed and printed as is. */
const NUMERIC = new Set(['count', 'days', 'hours', 'minutes', 'n', 'removed', 'total']);
/** Counts whose parameter has only a letter for a name. */
const NUMERIC_IN = { 'deepCleanV3.protected.banner': ['a'], 'junkFiles.progress': ['entries'], 'dashboard.driveHealth.uncorrectedErrors': ['read', 'write'] };
/** Parameters named like a count that hold a size. */
const TEXT_IN = { 'quarantine.summary.phrase': ['total'], 'quarantine.summary.withLimit': ['total'] };
const numericIn = (key) => (name) => (NUMERIC.has(name) && !(TEXT_IN[key] ?? []).includes(name)) || (NUMERIC_IN[key] ?? []).includes(name);
/** True/false parameters. */
const FLAGS = new Set(['sizeKnown', 'atLeast']);
/** Values each numeric parameter is classified over and checked at. */
const SAMPLE = [
  ...Array.from({ length: 3001 }, (_, n) => n),
  9999, 10000, 10001, 10101, 99999, 100000, 100001, 100101, 100111, 999999, 1000000, 1000001, 1000101, 2000000,
];
/** Values for a numeric parameter not being classified yet: long enough that
 * their digits can't be mistaken for anything else in the text. */
const NEUTRAL = [7777777, 8888888, 6666666];
const MOD = 100;

/** The plural category Fluent gives each SAMPLE number in each language, from
 * Rust (crates/prune-core/examples/plural_categories.rs): Fluent's CLDR data
 * is older than Node's and differs from it (Romanian 101-119, Hebrew 20, 30,
 * ...), and the selects must work on what Fluent applies. */
const CATEGORIES = (() => {
  const run = spawnSync('cargo', ['run', '-q', '-p', 'prune-core', '--example', 'plural_categories'], {
    cwd: join(repo, 'native'),
    input: JSON.stringify(SAMPLE),
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  });
  if (run.status !== 0) {
    console.error(run.stderr);
    process.exit(1);
  }
  const table = JSON.parse(run.stdout);
  return Object.fromEntries(Object.entries(table).map(([lang, cats]) => [lang, new Map(SAMPLE.map((n, i) => [n, cats[i]]))]));
})();
const rulesFor = (lang) => ({
  select(n) {
    const category = CATEGORIES[lang]?.get(n);
    if (category === undefined) throw new Error(`no Fluent category for ${lang} ${n}`);
    return category;
  },
});

const fail = (message) => {
  console.error(`fix-plurals: ${message}`);
  process.exit(1);
};
const lookup = (tree, path) => path.split('.').reduce((n, k) => (n != null && Object.hasOwn(n, k) ? n[k] : undefined), tree);
const fluentId = (key) => key.split('.').join('-');
const SENT_OPEN = '\u{E000}';
const SENT_CLOSE = '\u{E001}';
const sentinel = (name) => SENT_OPEN + name + SENT_CLOSE;

/** Same reading of a parameter list as convert-catalog.mjs. */
function parameters(fn) {
  const source = fn.toString();
  const match = /^\s*(?:async\s*)?(?:function\b[^(]*)?\(([^)]*)\)/.exec(source) ?? /^\s*([A-Za-z_$][\w$]*)\s*=>/.exec(source);
  const names = match?.[1].split(',').map((p) => p.trim()).filter(Boolean);
  if (!names?.every((n) => /^[A-Za-z][A-Za-z0-9_]*$/.test(n))) fail(`unreadable parameters in ${source.slice(0, 80)}`);
  return names;
}

/** `text` with every digit-bounded `String(value)` replaced by the
 * parameter's sentinel. */
const putBack = (text, name, value) =>
  text.replace(new RegExp(`(?<![0-9])${value}(?![0-9])`, 'g'), sentinel(name));
const occurrences = (text, value) => (text.match(new RegExp(`(?<![0-9])${value}(?![0-9])`, 'g')) ?? []).length;

// ---- deriving a select -------------------------------------------------------

/** The message as a tree: `{ text }` (with sentinels for placeables) or
 * `{ name, mod, variants: [{ key, node }] }`, the last variant the default. */
function derive(lang, fn, names, isNumeric) {
  const flag = names.find((n) => FLAGS.has(n));
  if (flag) {
    const [yes, no] = [true, false].map((value) =>
      derive(lang, (...rest) => fn(...names.map((n) => (n === flag ? value : rest.shift()))), names.filter((n) => n !== flag), isNumeric));
    return { name: flag, mod: null, variants: [{ key: 'true', node: yes }, { key: 'false', node: no }] };
  }
  const rules = rulesFor(lang);
  const call = (values) => String(fn(...names.map((n) => (n in values ? values[n] : sentinel(n)))));

  // fixed: { name: { value, members } } for the parameters outer selects set.
  function build(params, fixed) {
    const fixedValues = Object.fromEntries(Object.entries(fixed).map(([n, f]) => [n, f.value]));
    if (params.length === 0) return leaf(fixed, fixedValues);
    const [name, ...rest] = params;
    const neutral = Object.fromEntries(rest.map((n, i) => [n, NEUTRAL[i]]));
    const taken = new Set(Object.values(fixedValues));
    const formOf = new Map();
    const textAt = (n) => {
      let text = call({ ...fixedValues, ...neutral, [name]: n });
      for (const [other, value] of Object.entries(neutral)) text = putBack(text, other, value);
      return text;
    };
    for (const n of SAMPLE) if (!taken.has(n)) formOf.set(n, putBack(textAt(n), name, n));
    // A number an outer select already printed (days 1 under count 1): its
    // digits can't be told apart, so it takes the first form that reads the
    // same with it put in, or, if none does, its own text as written.
    const known = [...new Set(formOf.values())];
    for (const n of SAMPLE.filter((v) => taken.has(v))) {
      const text = textAt(n);
      formOf.set(n, known.find((form) => form.split(sentinel(name)).join(String(n)) === text) ?? text);
    }
    const groups = byCategory(formOf, (n) => rules.select(n)) ?? byLastTwoDigits(formOf, rules);
    if (!groups) fail(`${lang}: no select over $${name} reproduces 3.x`);
    const node = (select) => {
      const variants = select.variants.map(({ key, members, inner }) => {
        if (inner) return { key, node: node(inner) };
        const free = [...members].filter((n) => !taken.has(n));
        const value = (free.length > 0 ? free : [...members]).reduce((a, b) => Math.max(a, b));
        return { key, node: build(rest, { ...fixed, [name]: { value, members } }) };
      });
      return variants.length === 1 ? variants[0].node : { name, mod: select.mod, variants };
    };
    return node(groups);
  }

  function leaf(fixed, fixedValues) {
    let text = call(fixedValues);
    const values = Object.values(fixedValues);
    for (const [name, { value, members }] of Object.entries(fixed)) {
      if (values.filter((v) => v === value).length > 1) continue; // two parameters print the same digits
      // A class of one number may have it written as a word, or more than
      // once; it is put back only when that is unambiguous. Literal text is
      // right for that one number either way.
      if (members.size === 1 && occurrences(text, value) !== 1) continue;
      text = putBack(text, name, value);
    }
    return { text };
  }

  return build(names.filter(isNumeric), {});
}

/** `formOf` (number -> words) as a select: plural categories, each with the
 * words most of its numbers have, and an exact variant for each number whose
 * words differ from its category's. Null when such a number is MOD or
 * more: 3.x's rule then differs from the categories at numbers without end. */
function byCategory(formOf, category, mod = null) {
  // Each category's words: those most of its numbers have, and on a tie
  // those of its first number from 1 up (French `one` is 0 and 1: "1 program").
  const tallies = new Map();
  for (const [n, form] of [...formOf].sort(([a], [b]) => (a === 0) - (b === 0) || a - b)) {
    const tally = tallies.get(category(n)) ?? new Map();
    tally.set(form, (tally.get(form) ?? 0) + 1);
    tallies.set(category(n), tally);
  }
  const words = new Map(
    [...tallies].map(([cat, tally]) => [cat, [...tally].reduce((best, next) => (next[1] > best[1] ? next : best))[0]]),
  );
  const exceptions = [...formOf.keys()].filter((n) => formOf.get(n) !== words.get(category(n))).sort((a, b) => a - b);
  if (exceptions.some((n) => n >= MOD)) return null;
  if (new Set(formOf.values()).size === 1) return { mod, variants: [{ key: 'other', members: new Set(formOf.keys()) }] };
  // The default: `other`'s words, or where no whole number is `other`
  // (Polish, Russian: fractions only) the words most numbers have.
  const tally = new Map();
  for (const form of formOf.values()) tally.set(form, (tally.get(form) ?? 0) + 1);
  const fallback = words.get('other') ?? [...tally].sort((a, b) => b[1] - a[1])[0][0];
  const variants = exceptions.map((n) => ({ key: n, members: new Set([n]) }));
  const exact = new Set(exceptions);
  const named = new Set();
  for (const cat of ['zero', 'one', 'two', 'few', 'many']) {
    if (!words.has(cat) || words.get(cat) === fallback) continue;
    named.add(cat);
    variants.push({ key: cat, members: new Set([...formOf.keys()].filter((n) => !exact.has(n) && category(n) === cat)) });
  }
  const rest = new Set([...formOf.keys()].filter((n) => !exact.has(n) && !named.has(category(n))));
  if (rest.size === 0) fail('a select with nothing reaching its default');
  variants.push({ key: 'other', members: rest });
  return { mod, variants };
}

/** `{ $name -> [n] ... *[other] { MOD($name, 100) -> ... } }`: the words
 * follow the last two digits, classified by the language's categories as
 * any number from 0 to 99 is, and the numbers below 100 that don't follow
 * them get exact variants outside. Null when the words from 100 up don't
 * follow the last two digits either. */
function byLastTwoDigits(formOf, rules) {
  const byDigits = new Map();
  for (const [n, form] of formOf) {
    if (n < MOD) continue;
    if (byDigits.has(n % MOD) && byDigits.get(n % MOD) !== form) return null;
    byDigits.set(n % MOD, form);
  }
  if (byDigits.size !== MOD) return null;
  const digits = byCategory(byDigits, (m) => rules.select(m), MOD);
  const outer = [...formOf.keys()].filter((n) => n < MOD && formOf.get(n) !== byDigits.get(n)).sort((a, b) => a - b);
  const exact = new Set(outer);
  // The inner variants were found over 0..99; their members are the counts
  // with those last two digits.
  const inner = {
    mod: MOD,
    variants: digits.variants.map(({ key, members }) => ({
      key,
      members: new Set([...formOf.keys()].filter((n) => !exact.has(n) && members.has(n % MOD))),
    })),
  };
  return {
    mod: null,
    variants: [...outer.map((n) => ({ key: n, members: new Set([n]) })), { key: 'other', inner }],
  };
}

// ---- rendering, for the check against 3.x --------------------------------------

function render(node, values, rules) {
  if ('text' in node) {
    return node.text.replace(/\u{E000}([A-Za-z0-9_]+)\u{E001}/gu, (_, name) => String(values[name]));
  }
  let selector = values[node.name];
  if (typeof selector === 'boolean') return render(node.variants.find((v) => v.key === String(selector)).node, values, rules);
  if (node.mod) selector %= node.mod;
  const category = rules.select(selector);
  const chosen = node.variants.find((v) => (typeof v.key === 'number' ? v.key === selector : v.key === category)) ?? node.variants.at(-1);
  return render(chosen.node, values, rules);
}

// ---- writing Fluent ----------------------------------------------------------

const literal = (text) => `{"${text.replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"}`;

/** As convert-catalog.mjs's escapeLine: braces as string literals, and so
 * leading and trailing spaces and a leading "[", "*" or ".". */
function escapeText(text) {
  if (text.includes('\n') || text.includes('\r')) fail(`a variant with a line break: ${JSON.stringify(text)}`);
  if (text === '') return '{""}';
  let body = text.replace(/[{}]/g, (brace) => literal(brace));
  const lead = /^ +/.exec(body);
  if (lead) body = literal(lead[0]) + body.slice(lead[0].length);
  else if (/^[[*.]/.test(body)) body = literal(body[0]) + body.slice(1);
  const trail = / +$/.exec(body);
  if (trail) body = body.slice(0, body.length - trail[0].length) + literal(trail[0]);
  return body.replace(/\u{E000}([A-Za-z][A-Za-z0-9_]*)\u{E001}/gu, '{ $$$1 }');
}

/** The lines of a node; the first goes after "id = " or "[key] ". */
function lines(node, indent) {
  if ('text' in node) return [escapeText(node.text)];
  const selector = node.mod ? `MOD($${node.name}, ${node.mod})` : `$${node.name}`;
  const out = [`{ ${selector} ->`];
  node.variants.forEach((variant, i) => {
    const isDefault = i === node.variants.length - 1;
    const [head, ...tail] = lines(variant.node, `${indent}    `);
    out.push(`${indent}${isDefault ? '   *' : '    '}[${variant.key}] ${head}`, ...tail);
  });
  out.push(`${indent}}`);
  return out;
}

function message(id, node) {
  if ('text' in node) return `${id} = ${escapeText(node.text)}`;
  return [`${id} =`, ...lines(node, '    ').map((l, i) => (i === 0 ? `    ${l}` : l))].join('\n');
}

// ---- main --------------------------------------------------------------------

const reviewPath = join(locales, 'needs-review.json');
const review = JSON.parse(readFileSync(reviewPath, 'utf8'));
const enNames = Object.fromEntries(keys.map((key) => [key, parameters(lookup(CATALOG.en, key))]));
let fixed = 0;
let left = 0;
let checked = 0;
const writes = new Map(); // written only once every message has passed

for (const lang of Object.keys(review)) {
  const wanted = keys.filter((k) => review[lang].includes(k));
  if (wanted.length === 0) continue;
  const file = join(locales, lang, 'prune.ftl');
  const source = readFileSync(file, 'utf8');
  const eol = source.includes('\r\n') ? '\r\n' : '\n';
  const fileLines = source.split(/\r?\n/);
  for (const key of wanted) {
    const fn = lookup(CATALOG[lang], key);
    const at = fileLines.findIndex((l) => l.startsWith(`${fluentId(key)} =`));
    if (typeof fn !== 'function' || at < 0) {
      console.log(`${lang} ${key}: not a function in 3.x or not in ${file}, left flagged`);
      left += 1;
      continue;
    }
    const names = parameters(fn);
    if (names.join() !== enNames[key].join()) fail(`${lang} ${key}: parameters (${names}) are not en's (${enNames[key]})`);
    const isNumeric = numericIn(key);
    const tree = derive(lang, fn, names, isNumeric);
    // The proof that the select is 3.x's function: every combination of
    // SAMPLE values (the second numeric parameter over a shorter range).
    const rules = rulesFor(lang);
    const numeric = names.filter(isNumeric);
    const flag = names.find((n) => FLAGS.has(n));
    const grids = numeric.map((_, i) => (i === 0 ? SAMPLE : SAMPLE.filter((n) => n <= 250 || n % 1000 === 0 || n % 100 === 1)));
    const strings = Object.fromEntries(names.filter((n) => !isNumeric(n)).map((n) => [n, `<${n}>`]));
    const visit = (i, values) => {
      if (i === numeric.length) {
        const expected = String(fn(...names.map((n) => values[n])));
        const got = render(tree, values, rules);
        if (got !== expected) fail(`${lang} ${key} ${JSON.stringify(values)}: 3.x says ${JSON.stringify(expected)}, the select gives ${JSON.stringify(got)}`);
        checked += 1;
        return;
      }
      for (const n of grids[i]) visit(i + 1, { ...values, [numeric[i]]: n });
    };
    for (const value of flag ? [true, false] : [null]) visit(0, flag ? { ...strings, [flag]: value } : strings);
    let end = at + 1;
    while (end < fileLines.length && /^\s+\S/.test(fileLines[end])) end += 1;
    const from = fileLines[at - 1]?.trim() === '# needs-review' ? at - 1 : at;
    const text = message(fluentId(key), tree);
    if (dryRun) console.log(`${lang}:\n${text}`);
    fileLines.splice(from, end - from, ...text.split('\n'));
    review[lang] = review[lang].filter((k) => k !== key);
    fixed += 1;
  }
  if (review[lang].length === 0) delete review[lang];
  writes.set(file, fileLines.join(eol));
}
writes.set(reviewPath, `${JSON.stringify(review, null, 2)}\n`);
if (!dryRun) for (const [file, text] of writes) writeFileSync(file, text);
console.log(`${dryRun ? 'would fix' : 'fixed'} ${fixed}, left flagged ${left}, ${checked} outputs checked against 3.x`);
process.exit(left > 0 ? 1 : 0);
