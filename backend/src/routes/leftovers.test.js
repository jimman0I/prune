import { describe, it, expect, beforeAll, afterAll, beforeEach, vi } from 'vitest';
import { startTestServer } from '../testSupport/routeServer.js';

/** POST /leftovers/scan, and the user's excluded folders.
 *
 * Settings -> Cleanup -> exclusions already kept Deep Clean and the Disk
 * Map out of chosen folders. The leftover scan ignored them, so a folder
 * the user had said never to touch could still be offered -- ticked by
 * default -- after an uninstall whose name happened to match it.
 * The leftover scan now skips excluded folders for the same reason.
 */

const scanForLeftovers = vi.fn();
vi.mock('../services/leftoverScan.js', () => ({ scanForLeftovers: (...a) => scanForLeftovers(...a) }));

const listInstalledPrograms = vi.fn(async () => [{ id: 'other', name: 'Other' }]);
vi.mock('../services/programs.js', () => ({ listInstalledPrograms: (...a) => listInstalledPrograms(...a) }));

const getTrace = vi.fn(async () => null);
const loadTraceFindings = vi.fn(async () => ({ files: [], registry: [], tasks: [], services: [] }));
vi.mock('../services/installTraces.js', async (importOriginal) => ({
  ...(await importOriginal()),
  getTrace: (...a) => getTrace(...a),
  loadTraceFindings: (...a) => loadTraceFindings(...a)
}));

let settings = {};
vi.mock('../services/settings.js', () => ({
  getSettings: async () => settings,
  updateSettings: async (p) => ({ ...settings, ...p })
}));

let server;
beforeAll(async () => { server = await startTestServer(); });
afterAll(async () => { await server.close(); });
beforeEach(() => {
  vi.clearAllMocks();
  settings = {};
  scanForLeftovers.mockResolvedValue({
    files: { ok: true, items: [
      { path: 'C:\\Users\\jim\\AppData\\Roaming\\Thing', sizeBytes: 10 },
      { path: 'C:\\Users\\jim\\AppData\\Roaming\\Keep\\Thing', sizeBytes: 20 },
      { path: 'D:\\Keep', sizeBytes: 30 },
      { path: 'D:\\Keeper', sizeBytes: 40 }
    ] },
    registryKeys: { ok: true, items: [{ path: 'HKCU\\Software\\Thing' }] },
    scheduledTasks: { ok: true, items: [] }
  });
});

const scan = (extra = {}) => server.call('/leftovers/scan', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ name: 'Thing', publisher: 'Acme', ...extra })
});

describe('POST /leftovers/scan: mode and anchors', () => {
  it('searches for a name only up to its first NUL, as Windows reads it', async () => {
    // Roblox's DisplayName ends in a NUL; carried into the scan, every part
    // of it failed.
    await scan({ name: 'Roblox Player for alex\u0000' });
    expect(scanForLeftovers).toHaveBeenCalledWith(expect.objectContaining({ name: 'Roblox Player for alex' }));
    expect((await scan({ name: '\u0000' })).status).toBe(400);
  });

  it('uses the mode in the request', async () => {
    await scan({ mode: 'advanced' });
    expect(scanForLeftovers).toHaveBeenCalledWith(expect.objectContaining({ mode: 'advanced' }));
  });

  it('falls back to the remembered mode, then to Moderate', async () => {
    settings = { leftoverScanMode: 'safe' };
    await scan();
    expect(scanForLeftovers).toHaveBeenLastCalledWith(expect.objectContaining({ mode: 'safe' }));
    settings = {};
    await scan();
    expect(scanForLeftovers).toHaveBeenLastCalledWith(expect.objectContaining({ mode: 'moderate' }));
  });

  it('turns an unrecognised mode into Moderate rather than passing it on', async () => {
    await scan({ mode: 'everything' });
    expect(scanForLeftovers).toHaveBeenCalledWith(expect.objectContaining({ mode: 'moderate' }));
  });

  it('hands the scanner the program\'s anchors, strings only', async () => {
    await scan({ anchors: { installLocation: 'D:\\Games\\Thing', registryKey: 'HKCU:\\Software\\Thing', evil: 'x', displayIcon: 42 } });
    expect(scanForLeftovers).toHaveBeenCalledWith(expect.objectContaining({
      anchors: { installLocation: 'D:\\Games\\Thing', registryKey: 'HKCU:\\Software\\Thing' }
    }));
  });

  it('also carries the icon and uninstaller paths, which anchor a program with no install location', async () => {
    await scan({ anchors: { displayIcon: 'D:\\A\\a.exe,0', uninstallString: '"D:\\A\\u.exe"' } });
    expect(scanForLeftovers).toHaveBeenCalledWith(expect.objectContaining({
      anchors: { displayIcon: 'D:\\A\\a.exe,0', uninstallString: '"D:\\A\\u.exe"' }
    }));
  });

  it('gives the scanner the installed programs, and the id of the one being uninstalled', async () => {
    await scan({ programId: 'thing-id' });
    const args = scanForLeftovers.mock.calls[0][0];
    expect(await args.installedPrograms).toEqual([{ id: 'other', name: 'Other' }]);
    expect(args.selfId).toBe('thing-id');
  });

  it('still scans when the installed list cannot be read', async () => {
    listInstalledPrograms.mockRejectedValueOnce(new Error('registry unreadable'));
    const res = await scan();
    expect(res.status).toBe(200);
    expect(await scanForLeftovers.mock.calls[0][0].installedPrograms).toEqual([]);
  });

  it('hands the scanner what the install monitor recorded, for a valid trace id', async () => {
    const id = 'ab12cd34ef56ab78';
    getTrace.mockResolvedValueOnce({ id, files: [{ path: 'D:\\T' }] });
    loadTraceFindings.mockResolvedValueOnce({ files: [{ path: 'D:\\T', sizeBytes: 1 }], registry: [], tasks: [], services: [] });
    await scan({ traceId: id });
    expect(getTrace).toHaveBeenCalledWith(id);
    expect(scanForLeftovers.mock.calls[0][0].traceFindings.files).toEqual([{ path: 'D:\\T', sizeBytes: 1 }]);
  });

  it('ignores a trace id that is not one, without reading anything', async () => {
    for (const traceId of ['..\\evil', '../evil', 'short', 42, {}]) await scan({ traceId });
    expect(getTrace).not.toHaveBeenCalled();
    expect(scanForLeftovers.mock.calls.every(([args]) => args.traceFindings === undefined)).toBe(true);
  });

  it('still scans when the trace cannot be read', async () => {
    getTrace.mockResolvedValueOnce({ id: 'ab12cd34ef56ab78' });
    loadTraceFindings.mockRejectedValueOnce(new Error('unreadable'));
    const res = await scan({ traceId: 'ab12cd34ef56ab78' });
    expect(res.status).toBe(200);
    expect(scanForLeftovers.mock.calls[0][0].traceFindings).toBeUndefined();
  });

  it('copes with anchors that are not an object', async () => {
    for (const anchors of ['D:\\x', 5, null, ['a']]) {
      const res = await scan({ anchors });
      expect(res.status).toBe(200);
    }
  });
});

describe('POST /leftovers/scan', () => {
  it('passes every result through when nothing is excluded', async () => {
    const res = await scan();
    expect(res.body.files.items).toHaveLength(4);
  });

  it('leaves out anything at or under an excluded folder', async () => {
    settings = { excludeFolders: ['C:\\Users\\jim\\AppData\\Roaming\\Keep', 'd:/keep/'] };
    const res = await scan();
    expect(res.body.files.items.map((i) => i.path)).toEqual([
      'C:\\Users\\jim\\AppData\\Roaming\\Thing',
      // "D:\Keeper" starts with "D:\Keep" as text and is not inside it.
      'D:\\Keeper'
    ]);
  });

  it('says how many it left out, so the review can mention it', async () => {
    settings = { excludeFolders: ['D:\\Keep'] };
    const res = await scan();
    expect(res.body.files.excluded).toBe(1);
  });

  it('does not touch the registry or task results', async () => {
    settings = { excludeFolders: ['C:\\'] };
    const res = await scan();
    expect(res.body.registryKeys.items).toHaveLength(1);
  });

  it('leaves out an excluded registry key and what is under it, and says how many', async () => {
    scanForLeftovers.mockResolvedValue({
      files: { ok: true, items: [] },
      registryKeys: { ok: true, items: [
        { path: 'HKEY_CURRENT_USER\\Software\\Thing' },
        { path: 'HKEY_CURRENT_USER\\Software\\Thing\\Sub' },
        { path: 'HKEY_CURRENT_USER\\Software\\ThingTwo' }
      ] },
      scheduledTasks: { ok: true, items: [] }
    });
    settings = { excludeRegistryKeys: ['HKCU\\Software\\Thing'] };
    const res = await scan();
    expect(res.body.registryKeys.items.map((i) => i.path)).toEqual(['HKEY_CURRENT_USER\\Software\\ThingTwo']);
    expect(res.body.registryKeys.excluded).toBe(2);
  });

  it('does not read a registry exclusion as a folder, or a folder as a registry key', async () => {
    settings = { excludeRegistryKeys: ['D:\\Keep'], excludeFolders: ['HKCU\\Software\\Thing'] };
    const res = await scan();
    expect(res.body.files.items).toHaveLength(4);
    expect(res.body.registryKeys.items).toHaveLength(1);
  });

  it('ignores an exclusion list that is not a list', async () => {
    settings = { excludeFolders: 'D:\\Keep' };
    const res = await scan();
    expect(res.body.files.items).toHaveLength(4);
  });
});
