// Install traces through Prune 3.x's own code: proof that what 4.0 writes, 3.x
// reads (and exports and imports), and the other way round
// (native/crates/prune-core/tests/monitor_with_3x.rs runs it).
//
//   node native/perf/traces-with-3x.mjs read   <store folder>
//   node native/perf/traces-with-3x.mjs write  <store folder>
//   node native/perf/traces-with-3x.mjs export <store folder> <out file>
//   node native/perf/traces-with-3x.mjs import <store folder> <in file>
//
// read:   3.x lists every trace in the folder, reads each, checks each passes
//         the sanitizer an import uses, and exports them all.
// write:  3.x saves one trace the way its monitor does; prints its id.
// export: 3.x writes a .prunetraces file of the folder's traces.
// import: 3.x imports a .prunetraces file into the folder (no program list).
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [mode, root, file] = process.argv.slice(2);
if (!mode || !root) throw new Error('usage: traces-with-3x.mjs read|write|export|import <store folder> [file]');
const repo = resolve(import.meta.dirname, '..', '..');
const load = (name) => import(pathToFileURL(join(repo, 'backend', 'src', 'services', name)).href);
const traces = await load('installTraces.js');
const tracefile = await load('installTraceFile.js');

if (mode === 'read') {
  const listed = await traces.listTraces({ root });
  let allPass = true;
  for (const item of listed) {
    const trace = await traces.getTrace(item.id, { root });
    if (!trace || !tracefile.sanitizeTrace(trace)) allPass = false;
  }
  const exported = await tracefile.buildTraceFile({ root, version: () => '3.3.0' });
  console.log(JSON.stringify({ listed, allPass, exported: exported.traces.length }));
} else if (mode === 'write') {
  const trace = {
    id: traces.newTraceId(), version: 1, createdAt: 1700000000000, durationMs: 42000, installer: 'C:\\dl\\three-x-setup.exe',
    program: {
      name: 'ThreeX App', publisher: 'Three X', version: '3.0', installLocation: 'C:\\Program Files\\ThreeX',
      uninstallString: '"C:\\Program Files\\ThreeX\\unins.exe"', key: 'HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ThreeX',
      registryKey: 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ThreeX'
    },
    alsoInstalled: [], files: [{ path: 'C:\\Program Files\\ThreeX', isDirectory: true, sizeBytes: 77 }], modifiedFileCount: 1,
    registry: [{ path: 'HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ThreeX' }],
    services: [], tasks: [], partial: false
  };
  await traces.saveTrace(trace, { root });
  console.log(JSON.stringify({ id: trace.id }));
} else if (mode === 'export') {
  const built = await tracefile.buildTraceFile({ root, version: () => '3.3.0' });
  writeFileSync(file, JSON.stringify(built));
  console.log(JSON.stringify({ traces: built.traces.length }));
} else if (mode === 'import') {
  const summary = await tracefile.importTraceFile(readFileSync(file, 'utf8'), { root, listPrograms: async () => [], now: () => 7 });
  console.log(JSON.stringify(summary));
} else {
  throw new Error(`unknown mode ${mode}`);
}
