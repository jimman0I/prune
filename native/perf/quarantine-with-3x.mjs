// Restoring with Prune 3.x's own code: proof that a batch 4.0 wrote goes back
// the way 3.x puts its own back
// (native/crates/prune-cli/tests/clean_end_to_end.rs runs it).
//
//   node native/perf/quarantine-with-3x.mjs
//
// Lists every batch under UNREVO_QUARANTINE_ROOT, newest first, restores each,
// and prints how many there were. It refuses to run without that folder named,
// so it can never reach the real Quarantine.
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

if (!process.env.UNREVO_QUARANTINE_ROOT) throw new Error('UNREVO_QUARANTINE_ROOT must name a folder');
const repo = resolve(import.meta.dirname, '..', '..');
const quarantine = await import(pathToFileURL(join(repo, 'backend', 'src', 'services', 'quarantine.js')).href);

const batches = await quarantine.listQuarantineBatches();
for (const batch of batches) await quarantine.restoreQuarantine(batch.batchDir);
console.log(JSON.stringify({ restored: batches.length }));
