import { describe, it, expect, beforeEach, afterEach } from 'vitest';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { tallyPath, removalCounts } from './pathTally.js';

let dir;
beforeEach(() => { dir = mkdtempSync(join(tmpdir(), 'prune-tally-')); });
afterEach(() => { rmSync(dir, { recursive: true, force: true }); });

describe('tallyPath', () => {
  it('measures a file as itself', async () => {
    const file = join(dir, 'a.txt');
    writeFileSync(file, '12345');
    expect(await tallyPath(file)).toEqual({ bytes: 5, files: 1, isDirectory: false });
  });

  it('adds up every file under a folder, at any depth', async () => {
    /* Real bug, 2026-12-08: a quarantined leftover folder was sized with
     * stat().size, which Windows reports as 0 for a folder, so "freeing
     * 0 B" was said about an install folder holding hundreds of megabytes. */
    const folder = join(dir, 'Vendor');
    mkdirSync(join(folder, 'cache', 'deep'), { recursive: true });
    writeFileSync(join(folder, 'settings.ini'), 'abc');
    writeFileSync(join(folder, 'cache', 'blob.bin'), '12345');
    writeFileSync(join(folder, 'cache', 'deep', 'x'), '1234567');
    expect(await tallyPath(folder)).toEqual({ bytes: 15, files: 3, isDirectory: true });
  });

  it('counts an empty folder as a folder with nothing in it', async () => {
    const folder = join(dir, 'Empty');
    mkdirSync(folder);
    expect(await tallyPath(folder)).toEqual({ bytes: 0, files: 0, isDirectory: true });
  });

  it('does not follow a link out of the folder', async () => {
    const outside = join(dir, 'outside');
    mkdirSync(outside);
    writeFileSync(join(outside, 'big.bin'), '1234567890');
    const folder = join(dir, 'Vendor');
    mkdirSync(folder);
    writeFileSync(join(folder, 'own.txt'), 'ab');
    // A junction needs no privilege on Windows, unlike a symbolic link.
    symlinkSync(outside, join(folder, 'link'), 'junction');
    expect(await tallyPath(folder)).toEqual({ bytes: 2, files: 1, isDirectory: true });
  });

  it('rejects a path that is not there, so a caller can say what it does then', async () => {
    await expect(tallyPath(join(dir, 'nope'))).rejects.toThrow();
  });
});

describe('removalCounts', () => {
  it('counts real files inside folders, folders, keys and single values apart', () => {
    const files = [
      { originalPath: 'C:\\A', isDirectory: true, fileCount: 120 },
      { originalPath: 'C:\\b.log', isDirectory: false, fileCount: 1 },
      { originalPath: 'C:\\c.log' } // an entry from before counts existed: one file
    ];
    const registry = ['HKCU:\\Software\\A', { path: 'HKCU:\\Software\\Run', valueName: 'A' }];
    expect(removalCounts(files, registry)).toEqual({
      folderCount: 1, fileCount: 122, registryKeyCount: 1, registryValueCount: 1
    });
  });

  it('is all zeros for nothing removed', () => {
    expect(removalCounts([], [])).toEqual({ folderCount: 0, fileCount: 0, registryKeyCount: 0, registryValueCount: 0 });
    expect(removalCounts(undefined, undefined)).toEqual({ folderCount: 0, fileCount: 0, registryKeyCount: 0, registryValueCount: 0 });
  });
});
