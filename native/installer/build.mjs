// Builds Prune 4's installer and its zip:
//   node native/installer/build.mjs [--skip-cargo]
//
// The two programs, a ready-made folder with them in it, 3.x's installer around
// that folder (electron-builder.config.cjs says why), and the checksums. What it
// makes is in native/target/installer/dist, under the names 3.x's updater expects.
// Nothing is published: the release is drafted by GitHub Actions.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { notices } from './licenses.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const native = join(here, '..');
const repo = join(native, '..');
const electron = join(repo, 'electron');
const out = join(native, 'target', 'installer');
const app = join(out, 'app');
const dist = join(out, 'dist');

/** More than this and something was packed that should not be. */
const MOST_MB = 25;

const say = (what) => console.log(`\n[installer] ${what}`);

if (!process.argv.includes('--skip-cargo')) {
  say('Building Prune.exe and prune-cli.exe');
  // RUSTFLAGS would replace .cargo/config.toml's, and with it the C runtime that
  // is built in.
  const env = { ...process.env };
  delete env.RUSTFLAGS;
  execFileSync('cargo', ['build', '--release', '--locked', '-p', 'prune-app', '-p', 'prune-cli'],
    { cwd: native, stdio: 'inherit', env });
}

say('Laying out the folder');
rmSync(out, { recursive: true, force: true });
mkdirSync(app, { recursive: true });
for (const name of ['Prune.exe', 'prune-cli.exe']) {
  const from = join(native, 'target', 'release', name);
  if (/vcruntime\d+\.dll/i.test(readFileSync(from, 'latin1'))) {
    throw new Error(`${name} needs the C++ runtime installed: it was built without native/.cargo/config.toml.`);
  }
  copyFileSync(from, join(app, name));
}
copyFileSync(join(here, 'prune-cli.cmd'), join(app, 'prune-cli.cmd'));
copyFileSync(join(repo, 'LICENSE'), join(app, 'LICENSE.txt'));
writeFileSync(join(app, 'THIRD-PARTY-LICENSES.txt'), notices(native).replace(/\n/g, '\r\n'), 'utf8');

say('Packing the installer and the zip');
execFileSync(process.execPath, [
  join(electron, 'node_modules', 'electron-builder', 'cli.js'),
  '--win', '--x64', '--prepackaged', app,
  '-c', join(here, 'electron-builder.config.cjs'),
  '--publish', 'never'
], { cwd: electron, stdio: 'inherit', env: { ...process.env, CSC_IDENTITY_AUTO_DISCOVERY: 'false' } });

say('Checksums');
const made = readdirSync(dist).filter((n) => /\.(exe|zip)$/i.test(n)).sort();
if (made.length !== 2) throw new Error(`Expected an installer and a zip in ${dist}, found: ${made.join(', ') || 'nothing'}.`);
for (const needed of ['latest.yml', `${made.find((n) => n.endsWith('.exe'))}.blockmap`]) statSync(join(dist, needed));
const lines = made.map((n) => `${createHash('sha256').update(readFileSync(join(dist, n))).digest('hex')}  ${n}`);
writeFileSync(join(dist, 'SHA256SUMS.txt'), `${lines.join('\n')}\n`, 'utf8');
for (const [i, name] of made.entries()) {
  const mb = statSync(join(dist, name)).size / 1048576;
  console.log(`  ${lines[i]}  ${mb.toFixed(1)} MB`);
  if (mb > MOST_MB) throw new Error(`${name} is over ${MOST_MB} MB.`);
}
