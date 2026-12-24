import { execFileSync } from 'node:child_process';
import { lstatSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { runPowerShellText, windowsPowerShellEnv } from '../../services/powershell.js';
import { shredPaths } from '../shredFile.js';

/** The `recyclebin.empty` action: empties this account's Recycle Bin, the way
 * Explorer's own "Empty Recycle Bin" does.
 *
 * It used to be an ordinary `delete` rule over `$Recycle.Bin\*`, and that could
 * never work: the built-in exclusions (cleanGuards.js) rightly keep every rule
 * out of that folder, so each file was held back and the bin stayed full.
 * Lifting the exclusion would have been worse. An administrator's clean would
 * have emptied every other account's bin as well, and moving a bin into
 * Quarantine frees nothing at all.
 *
 * So the removal setting is not consulted (these files were already deleted
 * once), nor is "ignore the last N hours", which protects a file some program
 * is still writing. "Overwrite before deleting" is: the files are destroyed here. */

/** Emptying a bin of hundreds of thousands of files is slow, and a second try
 * while Windows is still at it helps nobody. */
const EMPTY_TIMEOUT_MS = 10 * 60 * 1000;

/** This account's bin folder on each local drive. One short call answers both
 * questions, who is asking and which drives are local: a disconnected network
 * drive must not hold up a scan. */
export function ownBinFolders() {
  const script = "[Security.Principal.WindowsIdentity]::GetCurrent().User.Value; [IO.DriveInfo]::GetDrives() | Where-Object { $_.DriveType -in 'Fixed','Removable' } | ForEach-Object { $_.Name }";
  try {
    const out = execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script], {
      encoding: 'utf8', windowsHide: true, timeout: 15000, env: windowsPowerShellEnv(), stdio: ['ignore', 'pipe', 'ignore']
    });
    const [sid, ...drives] = out.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
    if (!/^S-1-[\d-]+$/.test(sid ?? '')) return [];
    return drives.map((drive) => join(drive, '$Recycle.Bin', sid));
  } catch {
    return [];
  }
}

/** Whether the bin on this PC could be found at all is a different answer from
 * "it is empty", but both mean there is nothing here to take. */
function sizeOf(path) {
  try {
    const info = lstatSync(path);
    if (!info.isDirectory()) return info.isFile() ? info.size : 0;
    return readdirSync(path).reduce((sum, name) => sum + sizeOf(join(path, name)), 0);
  } catch {
    return 0;
  }
}

/** What is in the bin, counted as Explorer counts it. Windows keeps a deleted
 * item as `$R...` (the file or folder itself) beside a small `$I...` that says
 * where it came from; only the first is something a person deleted. */
export function measureBin(folders) {
  const items = [];
  let sizeBytes = 0;
  for (const folder of folders) {
    let names;
    try { names = readdirSync(folder); } catch { continue; } // never used on that drive
    for (const name of names) {
      if (!/^\$R/i.test(name)) continue;
      const path = join(folder, name);
      items.push(path);
      sizeBytes += sizeOf(path);
    }
  }
  return { sizeBytes, fileCount: items.length, items };
}

export function scan({ folders = ownBinFolders() } = {}) {
  const { sizeBytes, fileCount } = measureBin(folders);
  return { sizeBytes, fileCount };
}

/** Clear-RecycleBin reports an error for a drive whose bin is already empty, so
 * its own word is not taken for anything: what is left is measured instead. */
function emptyRecycleBin() {
  return runPowerShellText('Clear-RecycleBin -Force -ErrorAction SilentlyContinue; exit 0', { timeoutMs: EMPTY_TIMEOUT_MS, retries: 0 });
}

export async function execute(guards = {}, { folders = ownBinFolders(), empty = emptyRecycleBin, shred = shredPaths } = {}) {
  const before = measureBin(folders);
  if (before.fileCount === 0) return { freedBytes: 0, skipped: [] };

  let reason = '';
  if (guards.overwritePasses > 0) {
    const { failed } = await shred(before.items, guards.overwritePasses);
    // Emptying now would delete them without the overwriting that was asked for.
    if (failed.length > 0) return { freedBytes: Math.max(0, before.sizeBytes - measureBin(folders).sizeBytes), skipped: failed };
  }
  try {
    await empty();
  } catch (err) {
    reason = `: ${err.message}`;
  }

  const after = measureBin(folders);
  return {
    // What actually went, not what was asked for.
    freedBytes: Math.max(0, before.sizeBytes - after.sizeBytes),
    skipped: [],
    ...(after.fileCount > 0
      ? { error: `Windows left ${after.fileCount} ${after.fileCount === 1 ? 'item' : 'items'} in the Recycle Bin${reason}` }
      : {})
  };
}
