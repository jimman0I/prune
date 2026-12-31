// Asks winget about every app in the Installer's list: ids get renamed and
// removed, so this is run before each release.  node native/tools/check-app-ids.mjs
import { execFile } from 'node:child_process';
import { readFileSync } from 'node:fs';

const list = readFileSync(new URL('../crates/prune-core/src/popular.rs', import.meta.url), 'utf8');
const apps = [...list.matchAll(/^ {4}(app|store)\(\w+, "([^"]+)", "([^"]+)"\),/gm)];

const ask = ([, kind, name, id]) => new Promise((done) => {
  const source = kind === 'store' ? 'msstore' : 'winget';
  const args = ['show', '--id', id, '--exact', '--source', source, '--disable-interactivity'];
  execFile('winget', args, (error) => done(error ? `${name} (${id}, ${source})` : null));
});

const gone = [];
for (let i = 0; i < apps.length; i += 8) {
  gone.push(...(await Promise.all(apps.slice(i, i + 8).map(ask))).filter(Boolean));
}
console.log(`${apps.length} asked, ${gone.length} not found.`);
for (const one of gone) console.log(`  ${one}`);
process.exitCode = gone.length || !apps.length ? 1 : 0;
