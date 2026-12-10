// Restores one Quarantine batch with Prune 3.x's own code: proof that a batch
// 4.0 wrote is one 3.x can put back (native/crates/prune-core/tests/
// uninstall_end_to_end.rs runs it).
//
//   node native/perf/restore-with-3x.mjs <batch folder>
//
// Calls restoreQuarantine from backend/src/services/quarantine.js, which moves
// each file back to where it was and imports each .reg file, then deletes the
// batch. Prints {"files":N,"regFiles":N} for what the manifest held.
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [batch] = process.argv.slice(2);
if (!batch) throw new Error('usage: restore-with-3x.mjs <batch folder>');
const repo = resolve(import.meta.dirname, '..', '..');
const { restoreQuarantine } = await import(pathToFileURL(join(repo, 'backend', 'src', 'services', 'quarantine.js')).href);
const manifest = await restoreQuarantine(batch);
console.log(JSON.stringify({ files: manifest.files?.length ?? 0, regFiles: manifest.regFiles?.length ?? 0 }));
