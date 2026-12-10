// Captures 3.x's leftover scan for every installed program, through 3.x's own
// /api/leftovers/scan route, for native/crates/prune-core/tests/leftovers_live.rs.
// Scans only: nothing is removed.
//
//   node native/perf/capture-3x-leftovers.mjs <capture folder> [port]
//
// Run by capture-3x.ps1 after the Applications capture, against the same 3.x
// backend (scratch settings, so no exclusions apply). Each request is built
// the way 3.x's uninstall dialog builds it (deriveSearchTerm, anchorsFor) and
// saved beside its answer, so the Rust test replays the exact same request.
//
// Writes leftovers-safe.json, leftovers-moderate.json, leftovers-advanced.json:
// { [programId]: { request, result } }. Advanced covers the ten largest programs.
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [out, port = '3199'] = process.argv.slice(2);
if (!out) throw new Error('usage: capture-3x-leftovers.mjs <capture folder> [port]');
const repo = resolve(import.meta.dirname, '..', '..');
const { deriveSearchTerm } = await import(pathToFileURL(join(repo, 'frontend/src/lib/searchTerm.js')).href);
const { anchorsFor } = await import(pathToFileURL(join(repo, 'frontend/src/lib/leftoverScanMode.js')).href);

const { programs } = JSON.parse(readFileSync(join(out, 'programs.json'), 'utf8'));
const largest = [...programs].sort((a, b) => (b.sizeBytes ?? 0) - (a.sizeBytes ?? 0)).slice(0, 10).map((p) => p.id);

async function scan(program, mode) {
  const request = {
    name: deriveSearchTerm(program.name),
    publisher: program.publisher,
    mode,
    anchors: anchorsFor(program),
    programId: program.id
  };
  const res = await fetch(`http://127.0.0.1:${port}/api/leftovers/scan`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request)
  });
  const result = await res.json();
  if (!res.ok) throw new Error(`${program.id} ${mode}: ${res.status} ${JSON.stringify(result)}`);
  return { request, result };
}

for (const mode of ['safe', 'moderate', 'advanced']) {
  const chosen = mode === 'advanced' ? programs.filter((p) => largest.includes(p.id)) : programs;
  const answers = {};
  const started = Date.now();
  for (const [i, program] of chosen.entries()) {
    answers[program.id] = await scan(program, mode);
    if ((i + 1) % 20 === 0) console.log(`${mode}: ${i + 1}/${chosen.length}`);
  }
  writeFileSync(join(out, `leftovers-${mode}.json`), JSON.stringify(answers));
  console.log(`${mode}: ${chosen.length} programs in ${((Date.now() - started) / 1000).toFixed(0)} s`);
}
