import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync, chmodSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

// The real one would empty the Recycle Bin of whoever runs these tests.
const emptied = vi.fn();
vi.mock('./cleanerActions/recycleBinEmpty.js', () => ({
  scan: () => ({ sizeBytes: 3000, fileCount: 2 }),
  execute: (...args) => emptied(...args)
}));

const { scanRule, executeRulesProgressively, rulePathsExist } = await import('./cleanerRules.js');
const { isExcluded } = await import('./cleanGuards.js');

const shipped = JSON.parse(readFileSync(fileURLToPath(new URL('../data/cleaners.json', import.meta.url)), 'utf8'));
const binRule = shipped.find((r) => r.id === 'recycle_bin');

let dir;
beforeEach(() => {
  dir = mkdtempSync(join(tmpdir(), 'prune-binrule-'));
  emptied.mockReset().mockResolvedValue({ freedBytes: 3000, skipped: [] });
  writeFileSync(join(dir, 'rules.json'), JSON.stringify([
    { id: 'cache', category: 'c', name: 'Cache', paths: [join(dir, 'cache')] },
    { ...binRule }
  ]));
  mkdirSync(join(dir, 'cache'));
  writeFileSync(join(dir, 'cache', 'a.tmp'), 'aaaa');
  process.env.UNREVO_CLEANERS_PATH = join(dir, 'rules.json');
  process.env.UNREVO_QUARANTINE_ROOT = join(dir, 'quarantine');
});
afterEach(() => {
  delete process.env.UNREVO_CLEANERS_PATH;
  delete process.env.UNREVO_QUARANTINE_ROOT;
  rmSync(dir, { recursive: true, force: true });
});

describe('the Recycle Bin rule', () => {
  it('is measured, and is always there', () => {
    expect(rulePathsExist(binRule)).toBe(true);
    expect(scanRule(binRule)).toMatchObject({ sizeBytes: 3000, fileCount: 2, present: true, accessible: true, heldCount: 0 });
  });

  it('counts as freed, never as moved', async () => {
    const summary = await executeRulesProgressively(['recycle_bin'], () => {});
    expect(summary).toMatchObject({ freedBytes: 3000, movedBytes: 0 });
  });

  it('runs before every other rule, so files the same clean sends to the bin stay in it', async () => {
    const order = [];
    const summary = await executeRulesProgressively(['cache', 'recycle_bin'], (r) => order.push(r.id), { removal: 'delete' });
    expect(order).toEqual(['recycle_bin', 'cache']);
    expect(summary).toMatchObject({ total: 2, executed: 2 });
  });

  it('passes on why Windows could not empty it', async () => {
    emptied.mockResolvedValue({ freedBytes: 0, skipped: [], error: 'Windows left 1 item in the Recycle Bin' });
    const summary = await executeRulesProgressively(['recycle_bin'], () => {});
    expect(summary.results[0].error).toMatch(/left 1 item/);
  });
});

describe('the shipped rules and the built-in exclusions', () => {
  it('no rule asks for files the exclusions always hold back, which would make it do nothing', () => {
    const paths = (rule) => [...(rule.paths ?? []), ...(rule.actions ?? []).flatMap((a) => a.paths ?? [])];
    const blocked = shipped.filter((r) => paths(r).some((p) => isExcluded(p.replace(/\*+$/, 'x')))).map((r) => r.id);
    // Known and left alone: it holds live malware samples, which the
    // exclusions name on purpose.
    expect(blocked).toEqual(['defender_quarantine']);
  });
});

describe('a file that is only marked read-only', () => {
  for (const removal of ['delete', 'quarantine']) {
    it(`is not "locked": ${removal} takes it`, async () => {
      const file = join(dir, 'cache', 'object');
      writeFileSync(file, 'xxxxxxxxxx');
      chmodSync(file, 0o444);
      const summary = await executeRulesProgressively(['cache'], () => {}, { removal });
      expect(summary.results[0].skipped).toEqual([]);
      expect(existsSync(file)).toBe(false);
      expect(summary.freedBytes + summary.movedBytes).toBe(14);
    });
  }
});
