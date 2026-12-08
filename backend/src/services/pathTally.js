import { lstat, readdir } from 'node:fs/promises';
import { join } from 'node:path';

/** What a removal takes away, measured the one way every destination uses.
 *
 * Real bug, found 2026-12-08: Quarantine sized each leftover with
 * stat().size, and Windows reports a folder's own size as 0. An install
 * folder holding hundreds of megabytes was quarantined as "0 B", so the
 * uninstall summary, the history log and the Dashboard's "freed" total all
 * left out every folder. The Recycle Bin and permanent destinations already
 * walked the tree; now all three share this. */

/** Bytes and files under a path, without following links: a junction in
 * AppData can point anywhere, and its target is not what is being removed.
 * A link counts as nothing. A child that cannot be read counts as nothing
 * rather than failing the whole tally; the path itself must exist. */
export async function tallyPath(path) {
  const info = await lstat(path);
  if (info.isSymbolicLink()) return { bytes: 0, files: 0, isDirectory: false };
  if (!info.isDirectory()) return { bytes: info.size, files: 1, isDirectory: false };
  let bytes = 0;
  let files = 0;
  let entries;
  try {
    entries = await readdir(path, { withFileTypes: true });
  } catch {
    return { bytes: 0, files: 0, isDirectory: true };
  }
  for (const entry of entries) {
    const child = await tallyPath(join(path, entry.name)).catch(() => ({ bytes: 0, files: 0 }));
    bytes += child.bytes;
    files += child.files;
  }
  return { bytes, files, isDirectory: true };
}

/** The counts a removal reports, from what it removed.
 *
 * `files` are the removed entries ({ isDirectory, fileCount }); one entry is
 * often a whole folder, so the real file count is the sum of what was inside.
 * An entry written before counts existed is one file. `registry` holds a
 * bare key path for a whole key, or { path, valueName } for one value in a
 * shared key such as Run; the two are counted apart. */
export function removalCounts(files = [], registry = []) {
  const list = Array.isArray(files) ? files : [];
  const keys = Array.isArray(registry) ? registry : [];
  const registryValueCount = keys.filter((e) => e && typeof e === 'object' && e.valueName).length;
  return {
    folderCount: list.filter((f) => f?.isDirectory).length,
    fileCount: list.reduce((sum, f) => sum + (f?.isDirectory ? (Number(f.fileCount) || 0) : (Number.isFinite(f?.fileCount) ? f.fileCount : 1)), 0),
    registryKeyCount: keys.length - registryValueCount,
    registryValueCount
  };
}
