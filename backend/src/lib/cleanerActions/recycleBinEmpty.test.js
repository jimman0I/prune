import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { mkdtempSync, mkdirSync, writeFileSync, existsSync, rmSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { measureBin, scan, execute } from './recycleBinEmpty.js';

// Never the real Recycle Bin: every test hands over its own folders and its
// own "empty", so nothing here can reach the one on this PC.
let bin;
beforeEach(() => {
  bin = mkdtempSync(join(tmpdir(), 'prune-bin-'));
  writeFileSync(join(bin, 'desktop.ini'), 'x'.repeat(50));
  writeFileSync(join(bin, '$IAAAAAA.txt'), 'x'.repeat(100));
  writeFileSync(join(bin, '$RAAAAAA.txt'), 'x'.repeat(1000));
  writeFileSync(join(bin, '$IBBBBBB'), 'x'.repeat(100));
  mkdirSync(join(bin, '$RBBBBBB', 'inner'), { recursive: true });
  writeFileSync(join(bin, '$RBBBBBB', 'inner', 'deep.bin'), 'x'.repeat(2000));
});
afterEach(() => rmSync(bin, { recursive: true, force: true }));

const windowsEmpties = () => vi.fn(async () => {
  for (const name of readdirSync(bin)) if (name.startsWith('$')) rmSync(join(bin, name), { recursive: true });
});

describe('measuring the Recycle Bin', () => {
  it('counts what Explorer counts: the deleted items, a folder as one, never the bookkeeping', () => {
    expect(measureBin([bin])).toMatchObject({ sizeBytes: 3000, fileCount: 2 });
  });

  it('reads a bin that was never used on that drive as empty', () => {
    expect(measureBin([join(bin, 'nope')])).toMatchObject({ sizeBytes: 0, fileCount: 0 });
  });

  it('is what the preview shows', () => {
    expect(scan({ folders: [bin] })).toEqual({ sizeBytes: 3000, fileCount: 2 });
  });
});

describe('emptying the Recycle Bin', () => {
  it('has Windows empty it, and reports the space as freed', async () => {
    const empty = windowsEmpties();
    const result = await execute({}, { folders: [bin], empty });
    expect(empty).toHaveBeenCalledTimes(1);
    expect(result).toEqual({ freedBytes: 3000, skipped: [] });
  });

  it('empties it whatever the removal setting says: moving a bin into Quarantine frees nothing', async () => {
    for (const guards of [{ removal: 'quarantine', autoQuarantine: true }, { autoQuarantine: false }, { skipRecentHours: 24 }]) {
      writeFileSync(join(bin, '$RCCCCCC'), 'x'.repeat(10));
      const result = await execute(guards, { folders: [bin], empty: windowsEmpties() });
      expect(result.freedBytes).toBeGreaterThan(0);
      expect(result.quarantineBatch).toBeUndefined();
      expect(result.recycled).toBeUndefined();
      expect(existsSync(join(bin, '$RCCCCCC'))).toBe(false);
    }
  });

  it('asks Windows nothing when it is already empty', async () => {
    const empty = vi.fn();
    expect(await execute({}, { folders: [join(bin, 'nope')], empty })).toEqual({ freedBytes: 0, skipped: [] });
    expect(empty).not.toHaveBeenCalled();
  });

  it('never claims what is still there, and says so', async () => {
    const empty = vi.fn(async () => rmSync(join(bin, '$RAAAAAA.txt')));
    const result = await execute({}, { folders: [bin], empty });
    expect(result.freedBytes).toBe(1000);
    expect(result.error).toMatch(/1 item/);
  });

  it('reports a failed call with its reason', async () => {
    const empty = vi.fn(async () => { throw new Error('no shell'); });
    const result = await execute({}, { folders: [bin], empty });
    expect(result.freedBytes).toBe(0);
    expect(result.error).toMatch(/no shell/);
  });

  it('overwrites the files first when that is switched on', async () => {
    const shred = vi.fn(async () => ({ failed: [] }));
    const empty = windowsEmpties();
    await execute({ overwritePasses: 3 }, { folders: [bin], empty, shred });
    expect(shred).toHaveBeenCalledWith([join(bin, '$RAAAAAA.txt'), join(bin, '$RBBBBBB')], 3);
    expect(empty).toHaveBeenCalledTimes(1);
  });

  it('leaves the bin alone when a file could not be overwritten, rather than doing less than was asked', async () => {
    const shred = vi.fn(async () => ({ failed: [{ path: join(bin, '$RAAAAAA.txt'), reason: 'EBUSY' }] }));
    const empty = vi.fn();
    const result = await execute({ overwritePasses: 1 }, { folders: [bin], empty, shred });
    expect(empty).not.toHaveBeenCalled();
    expect(result.skipped).toEqual([{ path: join(bin, '$RAAAAAA.txt'), reason: 'EBUSY' }]);
  });
});
