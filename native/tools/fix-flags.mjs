// Rewrites flagged messages whose 3.x function chose its words by a true/false
// argument (`(more) => more ? '...' : '...'`) as Fluent selects on that
// argument, for every language.
//
//   node native/tools/fix-flags.mjs <key>:<flag> [<key>:<flag> ...]
//
// The companion of fix-plurals.mjs, for the few messages whose choice is a
// flag rather than a count. Like it, this treats each language's function as
// a black box: it is called with the flag true and false (the other
// parameters as sentinels that become `{ $name }`), and the two answers are
// the select's variants:
//
//   key =
//       { $flag ->
//           [true] what 3.x says for true
//          *[false] what 3.x says for false
//       }
//
// 4.0 passes the flag as the string "true" or "false". A message whose two
// answers are the same becomes a plain pattern. The key's "# needs-review"
// line and its needs-review.json entry go.

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const locales = join(repo, 'native', 'crates', 'prune-core', 'locales');
const { CATALOG } = await import(pathToFileURL(join(repo, 'frontend', 'src', 'i18n', 'catalog.js')).href);
const { LANGUAGES } = await import(pathToFileURL(join(repo, 'frontend', 'src', 'i18n', 'languages.js')).href);

const fail = (message) => {
  console.error(`fix-flags: ${message}`);
  process.exit(1);
};
const specs = process.argv.slice(2).map((arg) => {
  const [key, flag] = arg.split(':');
  if (!key || !flag) fail(`expected <key>:<flag>, got ${arg}`);
  return { key, flag };
});
if (specs.length === 0) fail('name at least one <key>:<flag>');

const SENT_OPEN = '\u{E000}';
const SENT_CLOSE = '\u{E001}';
const lookup = (tree, path) => path.split('.').reduce((n, k) => (n != null && Object.hasOwn(n, k) ? n[k] : undefined), tree);
const fluentId = (key) => key.split('.').join('-');

function parameters(fn) {
  const source = fn.toString();
  const match = /^\s*(?:async\s*)?(?:function\b[^(]*)?\(([^)]*)\)/.exec(source) ?? /^\s*([A-Za-z_$][\w$]*)\s*=>/.exec(source);
  return match ? match[1].split(',').map((p) => p.trim()).filter(Boolean) : null;
}

/** Text as a Fluent variant value: braces as literals, sentinels as
 * placeables, and a first character Fluent would read as syntax quoted. */
function pattern(text) {
  let out = '';
  for (const part of text.split(SENT_OPEN)) {
    const close = part.indexOf(SENT_CLOSE);
    const [name, rest] = close >= 0 ? [part.slice(0, close), part.slice(close + 1)] : [null, part];
    if (name !== null) out += `{ $${name} }`;
    out += rest.replace(/[{}]/g, (c) => `{"${c}"}`);
  }
  if (/^[\s[*.]/.test(out)) out = `{"${out[0]}"}${out.slice(1)}`;
  if (/\s$/.test(out)) out = `${out.slice(0, -1)}{"${out.at(-1)}"}`;
  return out;
}

const review = JSON.parse(readFileSync(join(locales, 'needs-review.json'), 'utf8'));
let written = 0;
for (const { code } of LANGUAGES) {
  const path = join(locales, code, 'prune.ftl');
  let lines = readFileSync(path, 'utf8').replace(/\n$/, '').split('\n');
  for (const { key, flag } of specs) {
    const fn = lookup(CATALOG[code], key) ?? lookup(CATALOG.en, key);
    if (typeof fn !== 'function') fail(`${code}.${key} is not a function`);
    const names = parameters(fn);
    if (!names?.includes(flag)) fail(`${code}.${key} has no parameter "${flag}"`);
    const call = (value) => fn(...names.map((n) => (n === flag ? value : SENT_OPEN + n + SENT_CLOSE)));
    const [yes, no] = [call(true), call(false)];
    if (typeof yes !== 'string' || typeof no !== 'string') fail(`${code}.${key} does not return text`);
    const id = fluentId(key);
    const message = yes === no
      ? [`${id} = ${pattern(no)}`]
      : [`${id} =`, `    { $${flag} ->`, `        [true] ${pattern(yes)}`, `       *[false] ${pattern(no)}`, '    }'];
    const at = lines.findIndex((l) => l.startsWith(`${id} =`));
    if (at < 0) fail(`${code} has no message ${id}`);
    let end = at + 1;
    while (end < lines.length && /^[ \t]/.test(lines[end])) end++;
    const start = lines[at - 1] === '# needs-review' ? at - 1 : at;
    lines = [...lines.slice(0, start), ...message, ...lines.slice(end)];
    written++;
    if (review[code]) {
      review[code] = review[code].filter((k) => k !== key);
      if (review[code].length === 0) delete review[code];
    }
  }
  writeFileSync(path, `${lines.join('\n')}\n`, 'utf8');
}
writeFileSync(join(locales, 'needs-review.json'), `${JSON.stringify(review, null, 2)}\n`, 'utf8');
console.log(`wrote ${written} flag selects`);
