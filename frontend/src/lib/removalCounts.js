/** What an uninstall's leftover removal took away, read from its manifest.
 *
 * The backend counts while it removes (backend/src/services/pathTally.js):
 * real files inside each removed folder, folders, whole registry keys and
 * single values in shared keys, and the bytes measured before they went. A
 * manifest from before those counts existed (an old Quarantine batch, an
 * older backend) is read the way it was written: one file per entry, a
 * registry entry with a valueName is a value. One place reads them, so the
 * summary screen and the history log cannot disagree. */
export function removalCountsOf(manifest) {
  const files = Array.isArray(manifest?.files) ? manifest.files : [];
  const registry = Array.isArray(manifest?.registryKeys) ? manifest.registryKeys : [];
  const tasks = Array.isArray(manifest?.scheduledTasks?.removed) ? manifest.scheduledTasks.removed.length : 0;
  const valuesFromList = registry.filter((e) => e && typeof e === 'object' && e.valueName).length;
  const number = (v, fallback) => (Number.isFinite(v) ? v : fallback);
  return {
    folderCount: number(manifest?.folderCount, 0),
    fileCount: number(manifest?.fileCount, files.length),
    registryKeyCount: number(manifest?.registryKeyCount, registry.length - valuesFromList),
    registryValueCount: number(manifest?.registryValueCount, valuesFromList),
    taskCount: tasks,
    bytes: number(manifest?.totalSizeBytes, 0)
  };
}
