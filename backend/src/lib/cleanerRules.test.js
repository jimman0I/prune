import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { mkdtemp, rm, writeFile, mkdir, readFile } from 'node:fs/promises';
import { existsSync, readdirSync } from 'node:fs';
import * as fs from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import {
  expandPath,
  loadCleanerRules,
  scanRule,
  rulePathsExist,
  scanAllRules,
  executeRule,
  executeRules,
  executeRulesProgressively,
  scanRulesProgressively,
  scanRuleAsync,
  normalizeRule
} from './cleanerRules.js';
import { BACKUP, TMP, VIM_SWAP_USER, DS_STORE, THUMBS_DB } from './cleanerActions/deepscan.js';
import * as sqliteVacuum from './cleanerActions/sqliteVacuum.js';

// Every raw path string a rule names, however it names it -- the legacy
// flat `paths` array, or an `actions` array whose entries carry either a
// single `path` (the bespoke single-file action types: sqlite.vacuum,
// json, cookie, chrome.*, mozilla.*) or their own `paths` array (a
// `delete` action nested inside an actions-array rule). Shared by every
// structural test below that walks the real rule set path-by-path -- a
// rule converted to `actions` is not exempt from any of them.
function allRulePaths(rule) {
  const paths = [...(rule.paths || [])];
  for (const action of rule.actions || []) {
    if (action.path) paths.push(action.path);
    if (action.paths) paths.push(...action.paths);
  }
  return paths;
}

// node:fs's ESM namespace is frozen -- vi.spyOn can't redefine its exports
// directly. Same vi.mock partial-passthrough workaround cleanup.test.js/
// diskScan.test.js already establish: fs.promises.open becomes a real
// vi.fn() (still calling through to the real implementation by default),
// so one test can swap in a throwing implementation for a single specific
// path -- simulating a real Windows exclusive lock without needing to
// hold a genuine OS-level handle open (Node's own fs.open defaults to a
// SHARING mode that a second in-process open() would NOT actually
// conflict with, so a real handle can't be used to test this).
vi.mock('node:fs', async (importOriginal) => {
  const actual = await importOriginal();
  return { ...actual, promises: { ...actual.promises, open: vi.fn(actual.promises.open) }, __actualPromises: actual.promises };
});

let appDataDir;
let localAppDataDir;
let quarantineDir;
let savedEnv;

const ENV_KEYS = ['APPDATA', 'LOCALAPPDATA', 'UNREVO_QUARANTINE_ROOT', 'ProgramFiles', 'ProgramFiles(x86)', 'USERPROFILE', 'HOME'];

beforeEach(async () => {
  appDataDir = await mkdtemp(join(tmpdir(), 'unrevo-cleaner-appdata-'));
  localAppDataDir = await mkdtemp(join(tmpdir(), 'unrevo-cleaner-localappdata-'));
  quarantineDir = await mkdtemp(join(tmpdir(), 'unrevo-cleaner-quarantine-'));
  savedEnv = Object.fromEntries(ENV_KEYS.map(k => [k, process.env[k]]));
  process.env.APPDATA = appDataDir;
  process.env.LOCALAPPDATA = localAppDataDir;
  process.env.UNREVO_QUARANTINE_ROOT = quarantineDir;
  // The Deep scan rules walk the user's profile. Point it at an empty temp
  // folder so no test ever walks (let alone touches) the real one.
  process.env.USERPROFILE = localAppDataDir;
  process.env.HOME = localAppDataDir;
});

afterEach(async () => {
  fs.promises.open.mockImplementation(fs.__actualPromises.open);
  vi.restoreAllMocks();
  for (const key of ENV_KEYS) {
    if (savedEnv[key] === undefined) delete process.env[key];
    else process.env[key] = savedEnv[key];
  }
  await rm(appDataDir, { recursive: true, force: true });
  await rm(localAppDataDir, { recursive: true, force: true });
  await rm(quarantineDir, { recursive: true, force: true });
});

describe('expandPath', () => {
  it('expands %APPDATA% from the real env var', () => {
    expect(expandPath('%APPDATA%\\discord\\Cache')).toBe(join(appDataDir, 'discord', 'Cache'));
  });

  it('expands %LOCALAPPDATA% from the real env var', () => {
    expect(expandPath('%LOCALAPPDATA%\\Spotify\\Storage')).toBe(join(localAppDataDir, 'Spotify', 'Storage'));
  });

  it('is case-insensitive on the token itself', () => {
    expect(expandPath('%appdata%\\x')).toBe(join(appDataDir, 'x'));
  });

  it('expands a leading ~ to the home directory', () => {
    const result = expandPath('~\\some\\folder');
    expect(result.startsWith(process.env.USERPROFILE || result)).toBeTypeOf('boolean'); // sanity: doesn't throw
    expect(result.endsWith(join('some', 'folder'))).toBe(true);
  });

  it('leaves a path with no recognized token untouched', () => {
    expect(expandPath('C:\\Windows\\Minidump')).toBe('C:\\Windows\\Minidump');
  });

  it('expands every token the real cleaners.json actually uses', () => {
    // A token the rule set references but expandPath doesn't know stays
    // literal, so the path silently never matches and the rule reads as a
    // permanent "0 B / not installed" -- a dud nobody notices. This walks
    // the real rule set and fails if any token slipped in unsupported.
    const tokens = new Set();
    for (const rule of loadCleanerRules()) {
      for (const rawPath of allRulePaths(rule)) {
        for (const match of rawPath.match(/%[A-Z_()0-9]+%/gi) || []) tokens.add(match.toUpperCase());
      }
    }
    expect(tokens.size).toBeGreaterThan(0);
    for (const token of tokens) {
      expect(expandPath(token), `${token} is used in cleaners.json but expandPath leaves it literal`).not.toContain('%');
    }
  });
});

describe('loadCleanerRules', () => {
  it('loads the real cleaners.json as an array of rules with the documented shape', () => {
    const rules = loadCleanerRules();
    expect(Array.isArray(rules)).toBe(true);
    expect(rules.length).toBeGreaterThan(5);
    for (const rule of rules) {
      expect(rule).toHaveProperty('id');
      expect(rule).toHaveProperty('category');
      expect(rule).toHaveProperty('name');
      expect(rule).toHaveProperty('is_safe');
      // One of the three real shapes a rule can be written in: the legacy
      // flat `paths`/`command`, or the richer `actions` array (added for
      // sqlite.vacuum/winreg/json/cookie/chrome.*/mozilla.* rules).
      expect(rule.paths || rule.command || rule.actions).toBeTruthy();
    }
  });

  it('has no duplicate rule ids', () => {
    const rules = loadCleanerRules();
    const ids = rules.map(r => r.id);
    expect(new Set(ids).size).toBe(ids.length);
  });
});

describe('scanRule', () => {
  it('sums real file sizes under a directory rule, recursively', async () => {
    const dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(join(dir, 'nested'), { recursive: true });
    await writeFile(join(dir, 'a.bin'), '12345'); // 5 bytes
    await writeFile(join(dir, 'nested', 'b.bin'), '1234567890'); // 10 bytes

    const rule = { id: 'discord_cache', paths: ['%APPDATA%\\discord\\Cache'] };
    const result = scanRule(rule);

    expect(result.sizeBytes).toBe(15);
    expect(result.fileCount).toBe(2);
  });

  it('returns 0 bytes, not an error, for a path that does not exist', () => {
    const rule = { id: 'nonexistent', paths: ['%APPDATA%\\NeverInstalled\\Cache'] };
    const result = scanRule(rule);
    expect(result.sizeBytes).toBe(0);
    expect(result.fileCount).toBe(0);
    expect(result.error).toBeFalsy();
  });

  it('matches a filename glob (thumbcache_*.db) against real files, not the whole directory', async () => {
    const dir = join(localAppDataDir, 'Microsoft', 'Windows', 'Explorer');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'thumbcache_256.db'), '12345'); // 5 bytes -- matches
    await writeFile(join(dir, 'thumbcache_1024.db'), '1234567890'); // 10 bytes -- matches
    await writeFile(join(dir, 'iconcache_idx.db'), 'xxxxxxxxxxxxxxx'); // 15 bytes -- must NOT match

    const rule = { id: 'thumbnail_cache_deep', paths: ['%LOCALAPPDATA%\\Microsoft\\Windows\\Explorer\\thumbcache_*.db'] };
    const result = scanRule(rule);

    expect(result.sizeBytes).toBe(15); // only the two thumbcache_ files
    expect(result.fileCount).toBe(2);
  });

  it('matches a wildcard directory segment (Firefox-style randomized profile names)', async () => {
    const profile1 = join(localAppDataDir, 'Mozilla', 'Firefox', 'Profiles', 'abc123.default-release', 'cache2');
    const profile2 = join(localAppDataDir, 'Mozilla', 'Firefox', 'Profiles', 'xyz789.default', 'cache2');
    await mkdir(profile1, { recursive: true });
    await mkdir(profile2, { recursive: true });
    await writeFile(join(profile1, 'entry1'), '12345'); // 5 bytes
    await writeFile(join(profile2, 'entry2'), '12345'); // 5 bytes

    const rule = { id: 'firefox_deep_cache', paths: ['%LOCALAPPDATA%\\Mozilla\\Firefox\\Profiles\\*\\cache2'] };
    const result = scanRule(rule);

    expect(result.sizeBytes).toBe(10); // both profiles' cache2 folders summed
    expect(result.fileCount).toBe(2);
  });

  it('returns a null size for a command-based rule -- nothing to preview', () => {
    const rule = { id: 'dns_cache', command: 'ipconfig /flushdns' };
    const result = scanRule(rule);
    expect(result.sizeBytes).toBeNull();
    expect(result.fileCount).toBeNull();
  });
});

describe('scanRule -- requiresProgram gate', () => {
  it('reports present:false and 0 bytes when the required program is not in guards.installedProgramNames, even though the folder genuinely exists', async () => {
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345'); // 5 real bytes, would normally count

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'], requiresProgram: 'Some Game' };
    const result = scanRule(rule, { installedProgramNames: new Set(['other program']) });

    expect(result.present).toBe(false);
    expect(result.sizeBytes).toBe(0);
    expect(result.fileCount).toBe(0);
  });

  it('scans normally when the required program IS in guards.installedProgramNames', async () => {
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345'); // 5 real bytes

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'], requiresProgram: 'Some Game' };
    const result = scanRule(rule, { installedProgramNames: new Set(['some game']) });

    expect(result.present).toBe(true);
    expect(result.sizeBytes).toBe(5);
  });

  it('matches case-insensitively', async () => {
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345');

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'], requiresProgram: 'Some Game' };
    const result = scanRule(rule, { installedProgramNames: new Set(['SOME GAME']) });

    expect(result.present).toBe(true);
  });

  it('is unaffected by requiresProgram when guards.installedProgramNames is not provided at all', async () => {
    // scanAllRules() with no guards, and every other existing caller that
    // never heard of this feature, must keep working exactly as before.
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345');

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'] }; // no requiresProgram at all
    const result = scanRule(rule);

    expect(result.present).toBe(true);
    expect(result.sizeBytes).toBe(5);
  });
});

describe('rulePathsExist -- requiresProgram gate', () => {
  it('returns false when the required program is not installed, even though the folder exists', async () => {
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345');

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'], requiresProgram: 'Some Game' };
    expect(rulePathsExist(rule, { installedProgramNames: new Set(['other program']) })).toBe(false);
  });

  it('returns true when the required program is installed', async () => {
    const dir = join(appDataDir, 'some-game', 'Logs');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'game.log'), '12345');

    const rule = { id: 'some_game_logs', paths: ['%APPDATA%\\some-game\\Logs'], requiresProgram: 'Some Game' };
    expect(rulePathsExist(rule, { installedProgramNames: new Set(['some game']) })).toBe(true);
  });

  it('still works for a rule with no requiresProgram and no guards at all, exactly as before', async () => {
    const dir = join(appDataDir, 'plain-app', 'Cache');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'x'), '1');

    const rule = { id: 'plain_app_cache', paths: ['%APPDATA%\\plain-app\\Cache'] };
    expect(rulePathsExist(rule)).toBe(true);
  });
});

// Windows Defender's scan-history folders (Scans\History\Results\Quick) stat
// as EPERM to an unelevated process. "Access denied" is only ever the answer
// for something that exists to deny, so it counts as present -- otherwise the
// row dims and "hide cleaners that don't apply" hides it, instead of showing
// "needs admin". The folder is deliberately never created here: the spy alone
// stands in for the ACL.
describe('access-denied paths count as present', () => {
  function denyStat(deniedPath) {
    const realStat = fs.statSync;
    vi.spyOn(fs, 'statSync').mockImplementation((target, options) => {
      if (String(target) === deniedPath) {
        throw Object.assign(new Error('EPERM: operation not permitted'), { code: 'EPERM' });
      }
      return realStat(target, options);
    });
  }

  it('scanRule reports present:true, accessible:false, 0 bytes for a path that stats EPERM', () => {
    denyStat(join(appDataDir, 'Denied', 'Quick'));

    const result = scanRule({ id: 'denied', paths: ['%APPDATA%\\Denied\\Quick'] });

    expect(result.present).toBe(true);
    expect(result.accessible).toBe(false);
    expect(result.sizeBytes).toBe(0);
  });

  it('rulePathsExist is true for a path that stats EPERM', () => {
    denyStat(join(appDataDir, 'Denied', 'Quick'));

    expect(rulePathsExist({ id: 'denied', paths: ['%APPDATA%\\Denied\\Quick'] })).toBe(true);
  });

  it('rulePathsExist is false for a path that is genuinely absent (ENOENT)', () => {
    expect(rulePathsExist({ id: 'denied', paths: ['%APPDATA%\\Denied\\Quick'] })).toBe(false);
  });
});

// The pre-scan tree (GET /api/deep-clean/rules) used to read only
// `rule.paths`, so every actions-form rule -- browser history, cookies,
// autofill -- reported present:false before a scan and got hidden by "hide
// cleaners that don't apply".
describe('rulePathsExist -- actions-form rules', () => {
  it('a delete action is present when its folder exists, absent when it does not', async () => {
    const rule = { id: 'a', actions: [{ type: 'delete', paths: ['%APPDATA%\\ActDir'] }] };
    expect(rulePathsExist(rule)).toBe(false);

    await mkdir(join(appDataDir, 'ActDir'), { recursive: true });
    expect(rulePathsExist(rule)).toBe(true);
  });

  it('a chrome.history action resolves its wildcard path to a real file', async () => {
    const rule = { id: 'h', actions: [{ type: 'chrome.history', path: '%APPDATA%\\Prof\\*\\History' }] };
    expect(rulePathsExist(rule)).toBe(false);

    await mkdir(join(appDataDir, 'Prof', 'Default'), { recursive: true });
    await writeFile(join(appDataDir, 'Prof', 'Default', 'History'), 'x');
    expect(rulePathsExist(rule)).toBe(true);
  });

  it('a winreg action is kept visible (unmeasured) without touching the registry', () => {
    const rule = { id: 'r', actions: [{ type: 'winreg', key: 'HKCU\\Software\\Nothing-here' }] };
    expect(rulePathsExist(rule)).toBe(true);
  });

  it('a shell action is kept visible', () => {
    expect(rulePathsExist({ id: 's', actions: [{ type: 'shell', command: 'x' }] })).toBe(true);
  });

  it('a malformed rule is false, never a throw that would 500 the whole /rules list', () => {
    expect(rulePathsExist({ id: 'x' })).toBe(false);
    expect(rulePathsExist({ id: 'x', actions: [] })).toBe(false);
    expect(rulePathsExist({ id: 'x', actions: [{ type: 'delete' }] })).toBe(false);
    expect(rulePathsExist({ id: 'x', actions: [{ type: 'delete', paths: 'not-an-array' }] })).toBe(false);
    expect(rulePathsExist({ id: 'x', actions: [{ type: 'delete', paths: [null, 5] }] })).toBe(false);
  });

  it('a ** path under a missing base is false, and true once a match exists', async () => {
    const rule = { id: 'g', paths: ['%APPDATA%\\missing\\**\\*.tmp'] };
    expect(rulePathsExist(rule)).toBe(false);

    const exists = { id: 'g2', paths: ['%APPDATA%\\exists\\**\\*.tmp'] };
    expect(rulePathsExist(exists)).toBe(false);
    await mkdir(join(appDataDir, 'exists', 'sub'), { recursive: true });
    await writeFile(join(appDataDir, 'exists', 'sub', 'a.tmp'), 'x');
    expect(rulePathsExist(exists)).toBe(true);
  });

  it('a mixed rule is present when any one action is: absent delete + present chrome.history', async () => {
    await mkdir(join(appDataDir, 'Prof', 'Default'), { recursive: true });
    await writeFile(join(appDataDir, 'Prof', 'Default', 'History'), 'x');
    const rule = {
      id: 'm',
      actions: [
        { type: 'delete', paths: ['%APPDATA%\\NoSuchDir'] },
        { type: 'chrome.history', path: '%APPDATA%\\Prof\\*\\History' }
      ]
    };
    expect(rulePathsExist(rule)).toBe(true);
  });
});

describe('scanAllRules', () => {
  it('groups every real rule from cleaners.json by category', () => {
    const grouped = scanAllRules();
    expect(Array.isArray(grouped)).toBe(true);
    // Grouped per application now, one group per cleaner, so
    // the headings are app names rather than the four broad buckets they
    // used to be.
    const categories = grouped.map(g => g.category);
    expect(categories).toContain('Brave');
    expect(categories).toContain('Discord');
    expect(categories).toContain('Windows');
    expect(categories).toContain('Developer tools');
    const allItems = grouped.flatMap(g => g.items);
    expect(allItems.length).toBe(loadCleanerRules().length);
    // every item carries a real computed size, not a stale/undefined one
    for (const item of allItems) {
      expect(item).toHaveProperty('sizeBytes');
    }
    // Deliberately generous: this one walks the REAL filesystem for all 40
    // rules, which on a machine with a large shader or npm cache takes
    // several seconds. It passed alone and intermittently failed in the
    // full suite at vitest's 5s default -- a timing flake, not a bug, but
    // one that would eventually be "fixed" by someone deleting the test.
    // The point of the test is that no rule in cleaners.json is silently
    // broken, and that's worth waiting for.
  }, 30000);
});

describe('executeRule', () => {
  it('quarantines matched files rather than deleting them outright', async () => {
    const dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir, { recursive: true });
    const filePath = join(dir, 'a.bin');
    await writeFile(filePath, '12345'); // 5 bytes

    const rule = { id: 'discord_cache', name: 'Discord Cache', paths: ['%APPDATA%\\discord\\Cache'] };
    const result = await executeRule(rule);

    expect(existsSync(filePath)).toBe(false); // gone from its original location
    expect(result.movedBytes).toBe(5);
    // Moved into Quarantine, not deleted: no space is free until it is emptied.
    expect(result.freedBytes).toBe(0);
    expect(result.skipped).toEqual([]);
    // it really landed in quarantine, not just vanished
    expect(existsSync(quarantineDir)).toBe(true);
    const { readdirSync } = await import('node:fs');
    const batches = readdirSync(quarantineDir);
    expect(batches.length).toBeGreaterThan(0);
  });

  it('skips a locked file gracefully and reports it, rather than throwing', async () => {
    const dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir, { recursive: true });
    const lockedPath = join(dir, 'locked.bin');
    const freePath = join(dir, 'free.bin');
    await writeFile(lockedPath, '12345'); // 5 bytes
    await writeFile(freePath, '1234567890'); // 10 bytes

    // Simulate a real Windows exclusive lock via the mock rather than a
    // genuine OS handle -- Node's own fs.open defaults to a sharing mode
    // a second in-process open() would NOT actually conflict with, so a
    // real handle can't reproduce this; only the throwing-fs.promises.open
    // mock can.
    const realOpen = fs.__actualPromises.open;
    fs.promises.open.mockImplementation((path, ...args) => {
      if (path === lockedPath) return Promise.reject(Object.assign(new Error('EBUSY: resource busy or locked'), { code: 'EBUSY' }));
      return realOpen(path, ...args);
    });

    const rule = { id: 'discord_cache', name: 'Discord Cache', paths: ['%APPDATA%\\discord\\Cache'] };
    const result = await executeRule(rule);

    expect(existsSync(freePath)).toBe(false); // the unlocked file still got cleaned
    expect(existsSync(lockedPath)).toBe(true); // the locked one is untouched
    expect(result.movedBytes).toBe(10);
    expect(result.skipped.length).toBe(1);
    expect(result.skipped[0].path).toBe(lockedPath);
  });

  it('runs a command-based rule directly, with no quarantine batch and no files touched', async () => {
    const rule = { id: 'dns_cache', name: 'DNS Cache', command: 'ipconfig /flushdns' };
    const result = await executeRule(rule);
    expect(result.freedBytes).toBe(0);
    expect(result.ranCommand).toBe(true);
  });
});

describe('executeRules', () => {
  it('runs multiple rules and sums their freed bytes into one summary', async () => {
    const dir1 = join(appDataDir, 'discord', 'Cache');
    const dir2 = join(appDataDir, 'Code', 'Cache');
    await mkdir(dir1, { recursive: true });
    await mkdir(dir2, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345'); // 5 bytes
    await writeFile(join(dir2, 'b.bin'), '1234567890'); // 10 bytes

    const summary = await executeRules(['discord_cache', 'vscode_cache']);

    expect(summary.movedBytes).toBe(15);
    expect(summary.results).toHaveLength(2);
  });

  it('reports an unknown rule id without throwing', async () => {
    const summary = await executeRules(['not_a_real_rule']);
    expect(summary.results[0].error).toBeTruthy();
    expect(summary.freedBytes).toBe(0);
  });
});

describe('executeRulesProgressively', () => {
  it('reports each cleaned rule one at a time, carrying its name and category', async () => {
    const dir1 = join(appDataDir, 'discord', 'Cache');
    const dir2 = join(appDataDir, 'Code', 'Cache');
    await mkdir(dir1, { recursive: true });
    await mkdir(dir2, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345'); // 5 bytes
    await writeFile(join(dir2, 'b.bin'), '1234567890'); // 10 bytes

    const seen = [];
    const summary = await executeRulesProgressively(['discord_cache', 'vscode_cache'], (item) => seen.push(item));

    expect(seen.map((i) => i.id)).toEqual(['discord_cache', 'vscode_cache']);
    expect(seen[0].name).toBeTruthy();
    expect(seen[0].category).toBeTruthy();
    expect(seen[0].movedBytes).toBe(5);
    expect(seen[1].movedBytes).toBe(10);
    expect(summary.movedBytes).toBe(15);
    expect(summary.executed).toBe(2);
    expect(summary.aborted).toBe(false);
  });

  it('reports an unknown rule id through onItem too, without throwing', async () => {
    const seen = [];
    const summary = await executeRulesProgressively(['not_a_real_rule'], (item) => seen.push(item));
    expect(seen[0].error).toBeTruthy();
    expect(summary.freedBytes).toBe(0);
  });

  it('stops early when the caller aborts, without cleaning the remaining ids', async () => {
    const dir1 = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir1, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345');

    const controller = new AbortController();
    const seen = [];
    const summary = await executeRulesProgressively(
      ['discord_cache', 'vscode_cache'],
      (item) => { seen.push(item); controller.abort(); },
      { signal: controller.signal }
    );

    expect(summary.aborted).toBe(true);
    expect(seen).toHaveLength(1);
  });

  it('still sums to the same total executeRules reports, wrapping this', async () => {
    const dir1 = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir1, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345');

    const summary = await executeRules(['discord_cache']);
    expect(summary.movedBytes).toBe(5);
  });
});

describe('scanRule presence detection', () => {
  it('reports present:false for an app that is not installed at all', async () => {
    const rule = { id: 'ghost', paths: ['%APPDATA%\\NeverInstalled\\Cache'] };
    const result = scanRule(rule);
    expect(result.present).toBe(false);
    expect(result.sizeBytes).toBe(0);
  });

  it('distinguishes an installed-but-empty cache from a missing one', async () => {
    // Both scan to 0 bytes; only `present` tells them apart, which is the
    // whole point -- "nothing to clean" and "not installed" are different
    // answers and the UI renders them differently.
    const dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir, { recursive: true });

    const result = scanRule({ id: 'discord_cache', paths: ['%APPDATA%\\discord\\Cache'] });

    expect(result.present).toBe(true);
    expect(result.sizeBytes).toBe(0);
  });

  it('reports present:true as soon as ONE of several paths exists', async () => {
    await mkdir(join(appDataDir, 'Code', 'Cache'), { recursive: true });

    const result = scanRule({
      id: 'vscode_cache',
      paths: ['%APPDATA%\\Code\\Cache', '%APPDATA%\\Code\\CachedData']
    });

    expect(result.present).toBe(true);
  });

  it('treats a command rule as always applicable', () => {
    expect(scanRule({ id: 'dns_cache', command: 'ipconfig /flushdns' }).present).toBe(true);
  });

  it('reports accessible:false for a directory that exists but refuses to be listed', async () => {
    // The real case this exists for is C:\Windows\Prefetch: it exists, it
    // routinely holds hundreds of MB, and listing it throws EPERM unless
    // Prune is elevated. Before this, that scanned as a flat "0 B" -- a
    // number that reads as "nothing to clean" and is simply wrong.
    const dir = join(appDataDir, 'Locked');
    await mkdir(dir, { recursive: true });

    const realReaddir = fs.readdirSync;
    vi.spyOn(fs, 'readdirSync').mockImplementation((target, options) => {
      if (String(target) === dir) {
        throw Object.assign(new Error('EPERM: operation not permitted'), { code: 'EPERM' });
      }
      return realReaddir(target, options);
    });

    const result = scanRule({ id: 'locked', paths: ['%APPDATA%\\Locked'] });

    expect(result.present).toBe(true);      // it's really there
    expect(result.sizeBytes).toBe(0);       // ...but 0 here means "unknown"
    expect(result.accessible).toBe(false);  // ...which is what this says out loud
  });

  it('reports accessible:true for an ordinary readable rule', async () => {
    const dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'a.bin'), '12345');

    expect(scanRule({ id: 'discord_cache', paths: ['%APPDATA%\\discord\\Cache'] }).accessible).toBe(true);
  });
});

/** The default selection decides what a user removes when they trust the
 * app, so the classification is worth pinning down rather than leaving to
 * whoever edits cleaners.json next.
 *
 * Real problem this came from (2026-09-02): Preview found 54.46 GB across
 * 40 rules and pre-selected none of them, so the footer read "Total space
 * to free: 0 B" and Clean sat disabled. After a 19-second scan that looks
 * exactly like a broken feature. */
describe('recommended defaults', () => {
  const rules = loadCleanerRules();

  it('marks every rule explicitly, so a new one is never recommended by omission', () => {
    for (const rule of rules) {
      expect(typeof rule.recommended, rule.id).toBe('boolean');
    }
  });

  it('recommends enough to make a scan immediately actionable', () => {
    // Of the rules that could be: one that loses data never is.
    const could = rules.filter(r => !r.risky).length;
    expect(rules.filter(r => r.recommended).length).toBeGreaterThan(could / 2);
  });

  it('never recommends a rule that costs a large re-download', () => {
    // Developer package caches restore on demand, but that restore can be
    // tens of gigabytes over the network. The user gets to choose.
    for (const id of ['npm_cache', 'yarn_cache', 'pip_cache', 'nuget_cache', 'gradle_cache', 'electron_builder_cache']) {
      expect(rules.find(r => r.id === id).recommended, id).toBe(false);
    }
  });

  it('never recommends a rule that loses something the user can see', () => {
    for (const id of ['recent_items_jumplists', 'defender_history', 'winrar_history']) {
      expect(rules.find(r => r.id === id).recommended, id).toBe(false);
    }
  });

  it('never recommends a rule that makes the machine slower afterwards', () => {
    expect(rules.find(r => r.id === 'windows_prefetch').recommended).toBe(false);
    expect(rules.find(r => r.id === 'windows_font_cache').recommended).toBe(false);
  });

  it('never recommends a command rule, which frees nothing', () => {
    for (const rule of rules.filter(r => r.command)) {
      expect(rule.recommended, rule.id).toBe(false);
    }
  });

  it('recommends the ordinary regenerating caches', () => {
    for (const id of ['discord_cache', 'chrome_cache', 'nvidia_shader_cache', 'thumbnail_cache_deep']) {
      expect(rules.find(r => r.id === id).recommended, id).toBe(true);
    }
  });

  // The browsers split into separate options, and the ones that lose
  // something the user would notice must never be ticked for them. Clean
  // moves everything to Quarantine first, but "recoverable" is not
  // "wanted" -- being signed out of every site is not a surprise a
  // cleaning tool should spring on anyone.
  it('never recommends an option that loses data', () => {
    const risky = rules.filter(r => r.risky);
    expect(risky.length).toBeGreaterThan(0);
    for (const rule of risky) {
      expect(rule.recommended, rule.id).toBe(false);
    }
  });

  it('marks the browser options that sign you out or lose tabs', () => {
    for (const id of ['brave_cookies', 'brave_sessions', 'chrome_history', 'edge_form_history']) {
      expect(rules.find(r => r.id === id)?.risky, id).toBe(true);
    }
    // ...and does not mark the ones that simply rebuild themselves.
    for (const id of ['brave_cache', 'brave_favicons']) {
      expect(rules.find(r => r.id === id)?.risky, id).toBeUndefined();
    }
  });

  it('carries `recommended` through the scan to the frontend', () => {
    const item = scanAllRules().flatMap(g => g.items).find(i => i.id === 'discord_cache');
    expect(item.recommended).toBe(true);
  }, 30000);
});

describe('normalizeRule', () => {
  it('synthesizes a delete action from a legacy paths rule, other fields carried through as-is', () => {
    const rule = { id: 'x', paths: ['%APPDATA%\\X\\Cache'] };
    expect(normalizeRule(rule)).toEqual({
      ...rule,
      actions: [{ type: 'delete', paths: ['%APPDATA%\\X\\Cache'] }]
    });
  });

  it('synthesizes a shell action from a legacy command rule', () => {
    const rule = { id: 'dns', command: 'ipconfig /flushdns' };
    expect(normalizeRule(rule)).toEqual({
      ...rule,
      actions: [{ type: 'shell', command: 'ipconfig /flushdns' }]
    });
  });

  it('passes an already-actions-shaped rule through untouched', () => {
    const rule = { id: 'y', actions: [{ type: 'sqlite.vacuum', path: '%APPDATA%\\Y\\db' }] };
    expect(normalizeRule(rule)).toBe(rule);
  });

  it('treats an empty actions array as already-normalized, not as "missing"', () => {
    // `[]` is truthy, so this takes the same early-return path as any other
    // already-actions-shaped rule, rather than falling through and trying
    // to synthesize a delete/shell action on top of it.
    const rule = { id: 'z', actions: [] };
    expect(normalizeRule(rule)).toBe(rule);
  });

  it('throws naming the rule id when a rule has none of actions/command/paths', () => {
    // Not currently reachable by any of the rules in cleaners.json, but
    // this function is a foundation later action-type work builds on --
    // a malformed rule should fail loudly right here, not several files
    // away as a confusing TypeError inside whatever action module tries
    // to act on an undefined target.
    expect(() => normalizeRule({ id: 'malformed' })).toThrow(/malformed/);
  });
});

describe('scanRulesProgressively', () => {
  it('reports every rule one at a time, in cleaners.json order', async () => {
    const seen = [];
    await scanRulesProgressively((item) => seen.push(item));
    const expected = loadCleanerRules().map(r => r.id);
    expect(seen.map(i => i.id)).toEqual(expected);
  }, 60000);

  it('gives each item the same shape the one-shot scan produces', async () => {
    const seen = [];
    await scanRulesProgressively((item) => seen.push(item));
    for (const item of seen) {
      expect(item).toHaveProperty('category');
      expect(item).toHaveProperty('name');
      expect(item).toHaveProperty('present');
      expect(item).toHaveProperty('recommended');
    }
  }, 60000);

  // The scan holds the event loop for ~19 seconds on a real machine. If
  // it never yielded, nothing written to the response would reach the
  // browser until the whole thing finished -- which is a progress bar
  // that appears only once there is no longer any progress to report.
  it('yields to the event loop between rules so output can actually flush', async () => {
    let ticked = false;
    setImmediate(() => { ticked = true; });
    let tickedByFirstItem = null;
    await scanRulesProgressively(() => {
      if (tickedByFirstItem === null) tickedByFirstItem = ticked;
    });
    // A timer scheduled before the scan started got to run during it.
    expect(ticked).toBe(true);
  }, 60000);

  it('stops early when the caller aborts, without throwing', async () => {
    const controller = new AbortController();
    const seen = [];
    const result = await scanRulesProgressively((item) => {
      seen.push(item);
      if (seen.length === 3) controller.abort();
    }, { signal: controller.signal });

    expect(result.aborted).toBe(true);
    expect(seen.length).toBeLessThan(loadCleanerRules().length);
  }, 60000);

  it('reports not aborted when it runs to completion', async () => {
    const result = await scanRulesProgressively(() => {});
    expect(result.aborted).toBe(false);
    expect(result.total).toBe(loadCleanerRules().length);
  }, 60000);
});

describe('actions-array rules', () => {
  it('sums freedBytes across a delete action AND a sqlite.vacuum action under one rule', async () => {
    const dir1 = join(appDataDir, 'mixed', 'cache');
    await mkdir(dir1, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345'); // 5 bytes

    const dbPath = join(appDataDir, 'mixed', 'test.db');
    const { makeBloatedDb } = await import('../testSupport/bloatedDb.js');
    await makeBloatedDb({ dbPath, scriptPath: join(appDataDir, 'mixed', 'setup.sql'), rows: 300 });
    const { statSync } = await import('node:fs');
    const dbSizeBefore = statSync(dbPath).size;

    const rule = {
      id: 'mixed', category: 'Test', name: 'Mixed rule',
      actions: [
        { type: 'delete', paths: ['%APPDATA%\\mixed\\cache'] },
        { type: 'sqlite.vacuum', path: '%APPDATA%\\mixed\\test.db' }
      ]
    };

    const result = await executeRule(rule);

    expect(result.movedBytes).toBe(5); // the quarantined 5-byte file
    expect(result.freedBytes).toBeGreaterThan(0); // the vacuum really reclaimed space in place
    expect(statSync(dbPath).size).toBeLessThan(dbSizeBefore);
  });

  it('reports registryKeysRemoved, not a fabricated freedBytes, for a winreg-only rule', async () => {
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    const testKey = `HKCU\\Software\\prune-dispatch-test-${process.pid}`;
    await execFileAsync('reg', ['add', testKey, '/v', 'Marker', '/d', 'x', '/f']);

    const rule = {
      id: 'reg-only', category: 'Test', name: 'Registry-only rule',
      actions: [{ type: 'winreg', key: testKey }]
    };

    const result = await executeRule(rule);

    expect(result.freedBytes).toBe(0);
    expect(result.registryKeysRemoved).toBe(1);

    try { await execFileAsync('reg', ['delete', testKey, '/f']); } catch { /* already gone, expected */ }
  });

  describe('winreg presence + single batch', () => {
    const KEY = `HKCU\\Software\\prune-rules-winreg-${process.pid}`;
    let regAsync;
    beforeEach(async () => {
      const { execFile } = await import('node:child_process');
      const { promisify } = await import('node:util');
      regAsync = promisify(execFile);
    });
    const cleanup = async () => { try { await regAsync('reg', ['delete', KEY, '/f']); } catch { /* gone */ } };

    it('a winreg-only rule whose keys do not exist scans present:false, sizeBytes:null', () => {
      const rule = { id: 'w1', category: 'Test', name: 'W1', actions: [{ type: 'winreg', key: `${KEY}\\A` }, { type: 'winreg', key: `${KEY}\\B` }] };
      const result = scanRule(rule);
      expect(result.present).toBe(false);
      expect(result.sizeBytes).toBeNull();
    });

    it('scans present when only the SECOND action key exists', async () => {
      try {
        await regAsync('reg', ['add', `${KEY}\\B`, '/v', 'x', '/d', '1', '/f']);
        const rule = { id: 'w2', category: 'Test', name: 'W2', actions: [{ type: 'winreg', key: `${KEY}\\A` }, { type: 'winreg', key: `${KEY}\\B` }] };
        expect(scanRule(rule).present).toBe(true);
      } finally { await cleanup(); }
    });

    it('a value action scans present only when that value exists', async () => {
      try {
        await regAsync('reg', ['add', KEY, '/v', 'V', '/d', '1', '/f']);
        const has = { id: 'w3', category: 'Test', name: 'W3', actions: [{ type: 'winreg', key: KEY, value: 'V' }] };
        const lacks = { id: 'w4', category: 'Test', name: 'W4', actions: [{ type: 'winreg', key: KEY, value: 'Nope' }] };
        expect(scanRule(has).present).toBe(true);
        expect(scanRule(lacks).present).toBe(false);
      } finally { await cleanup(); }
    });

    it('executeRule sends two winreg actions through exactly one quarantine batch', async () => {
      try {
        await regAsync('reg', ['add', `${KEY}\\A`, '/v', 'x', '/d', '1', '/f']);
        await regAsync('reg', ['add', `${KEY}\\B`, '/v', 'x', '/d', '1', '/f']);
        const rule = { id: 'w5', category: 'Test', name: 'W5', actions: [{ type: 'winreg', key: `${KEY}\\A` }, { type: 'winreg', key: `${KEY}\\B` }] };
        const result = await executeRule(rule);
        expect(result.registryKeysRemoved).toBe(2);
        expect(readdirSync(quarantineDir)).toHaveLength(1);
        const manifest = JSON.parse(await readFile(join(result.quarantineBatch, 'manifest.json'), 'utf8'));
        expect(manifest.registryKeys).toHaveLength(2);
      } finally { await cleanup(); }
    });
  });

  it('scans a sqlite.vacuum-only rule, reporting the file size as sizeBytes', async () => {
    const dbPath = join(appDataDir, 'solo.db');
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    await execFileAsync(sqliteVacuum.sqlite3ExePath(), [dbPath, 'CREATE TABLE t (id INTEGER);']);
    const { statSync } = await import('node:fs');
    const realSize = statSync(dbPath).size;

    const rule = { id: 'solo', category: 'Test', name: 'Solo vacuum', actions: [{ type: 'sqlite.vacuum', path: '%APPDATA%\\solo.db' }] };

    const result = scanRule(rule);

    expect(result.sizeBytes).toBe(realSize);
  });

  it('marks a real sqlite.vacuum-only execute result with vacuumed: true -- the frontend\'s only discriminator, since executeRule never returns fileCount', async () => {
    const dbPath = join(appDataDir, 'vacuum-marker.db');
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    await execFileAsync(sqliteVacuum.sqlite3ExePath(), [dbPath, 'CREATE TABLE t (id INTEGER);']);

    const rule = { id: 'vacuum-marker', category: 'Test', name: 'Vacuum marker', actions: [{ type: 'sqlite.vacuum', path: '%APPDATA%\\vacuum-marker.db' }] };

    const result = await executeRule(rule);

    expect(result.vacuumed).toBe(true);
  });

  it('never includes a vacuumed key on a delete-only rule\'s execute result', async () => {
    const dir = join(appDataDir, 'delete-only', 'cache');
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'a.bin'), '12345'); // 5 bytes

    const rule = { id: 'delete-only', category: 'Test', name: 'Delete only', actions: [{ type: 'delete', paths: ['%APPDATA%\\delete-only\\cache'] }] };

    const result = await executeRule(rule);

    expect('vacuumed' in result).toBe(false);
  });
});

describe('json action, wired', () => {
  it('scans a json-only rule, reporting the file size as sizeBytes and present correctly', async () => {
    const filePath = join(appDataDir, 'Preferences');
    await writeFile(filePath, JSON.stringify({ sync: { enabled: true } }));

    const rule = { id: 'json-scan', category: 'Test', name: 'JSON scan test', actions: [{ type: 'json', path: '%APPDATA%\\Preferences', address: 'sync' }] };

    const result = scanRule(rule);

    expect(result.sizeBytes).toBeGreaterThan(0);
    expect(result.present).toBe(true);
  });

  it('executes a json-only rule, removing the key and quarantining the original', async () => {
    const filePath = join(appDataDir, 'Preferences');
    await writeFile(filePath, JSON.stringify({ sync: { enabled: true }, keep: 1 }));

    const rule = { id: 'json-exec', category: 'Test', name: 'JSON exec test', actions: [{ type: 'json', path: '%APPDATA%\\Preferences', address: 'sync' }] };

    const result = await executeRule(rule);

    expect(result.movedBytes).toBeGreaterThan(0);
    const after = JSON.parse(await (await import('node:fs/promises')).readFile(filePath, 'utf8'));
    expect(after.sync).toBeUndefined();
    expect(after.keep).toBe(1);
  });

  it('sums freedBytes across a delete action AND a json action under one rule', async () => {
    const dir1 = join(appDataDir, 'mixed-json', 'cache');
    await mkdir(dir1, { recursive: true });
    await writeFile(join(dir1, 'a.bin'), '12345'); // 5 bytes

    const filePath = join(appDataDir, 'mixed-json', 'Preferences');
    await writeFile(filePath, JSON.stringify({
      dns_prefetching: { host_referral_list: Array.from({ length: 100 }, (_, i) => `h${i}.example.com`) }
    }));

    const rule = {
      id: 'mixed-json', category: 'Test', name: 'Mixed rule',
      actions: [
        { type: 'delete', paths: ['%APPDATA%\\mixed-json\\cache'] },
        { type: 'json', path: '%APPDATA%\\mixed-json\\Preferences', address: 'dns_prefetching/host_referral_list' }
      ]
    };

    const result = await executeRule(rule);

    expect(result.movedBytes).toBeGreaterThan(5); // the 5-byte file, plus a real JSON size reduction
  });
});

describe('cookie action, wired', () => {
  // Same fixture-building approach cookie.test.js already uses (not
  // exported from there, so reproduced minimally here): a real Chromium-
  // schema cookie SQLite database via the bundled sqlite3.exe CLI, not a
  // fake/hand-crafted file -- the dispatcher's cookie branch calls into
  // sqlite3.exe (via cookie.js's detectCookieTable/execute) and a
  // non-database stub would only prove the plumbing, not the real path.
  async function makeChromiumCookieDb(filePath, rows) {
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    const values = rows.map(({ host }) => `('${host}', 'name', 'value')`).join(',');
    const sql = `CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT); INSERT INTO cookies (host_key, name, value) VALUES ${values};`;
    await execFileAsync(sqliteVacuum.sqlite3ExePath(), [filePath, sql]);
  }

  it('scans a cookie-only rule, reporting the file size as sizeBytes and present correctly', async () => {
    const filePath = join(appDataDir, 'Cookies');
    await makeChromiumCookieDb(filePath, [{ host: 'example.com' }]);

    const rule = { id: 'cookie-scan', category: 'Test', name: 'Cookie scan test', actions: [{ type: 'cookie', path: '%APPDATA%\\Cookies' }] };

    const result = scanRule(rule);

    expect(result.sizeBytes).toBeGreaterThan(0);
    expect(result.present).toBe(true);
  });

  it('executes a cookie-only rule with an empty keep list, removing the whole file and quarantining it', async () => {
    const filePath = join(appDataDir, 'Cookies');
    await makeChromiumCookieDb(filePath, [{ host: 'example.com' }, { host: 'other.com' }]);

    const rule = { id: 'cookie-exec-whole', category: 'Test', name: 'Cookie exec whole-file test', actions: [{ type: 'cookie', path: '%APPDATA%\\Cookies' }] };

    const result = await executeRule(rule, { cookieKeepList: [] });

    expect(existsSync(filePath)).toBe(false);
    expect(result.movedBytes).toBeGreaterThan(0);
    expect(result.quarantineBatch).toBeTruthy();
  });

  it('executes a cookie-only rule with a matching keep list, keeping the file (surgical edit)', async () => {
    const filePath = join(appDataDir, 'Cookies');
    await makeChromiumCookieDb(filePath, [{ host: 'example.com' }, { host: 'other.com' }]);

    const rule = { id: 'cookie-exec-surgical', category: 'Test', name: 'Cookie exec surgical test', actions: [{ type: 'cookie', path: '%APPDATA%\\Cookies' }] };

    const result = await executeRule(rule, { cookieKeepList: ['example.com'] });

    expect(existsSync(filePath)).toBe(true);
    expect(typeof result.freedBytes).toBe('number');
    expect(Number.isFinite(result.freedBytes)).toBe(true);
    // quarantineBatch alone doesn't distinguish the surgical-edit branch
    // from the whole-file-delete branch (both set it) -- combined with the
    // file-still-existing check above, it does: only the surgical path
    // quarantines an edit while leaving the real file in place.
    expect(result.quarantineBatch).toBeTruthy();
    // The real, load-bearing proof: re-query the actual database via the
    // bundled sqlite3.exe CLI, same pattern cookie.test.js's own surgical-
    // edit tests already use -- the kept domain's row must have survived
    // and the non-kept domain's row must be gone, not just "some file
    // still exists with some byte count".
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    const remaining = await execFileAsync(sqliteVacuum.sqlite3ExePath(), [filePath, 'SELECT host_key FROM cookies ORDER BY host_key;']);
    const remainingHosts = remaining.stdout.trim().split(/\r?\n/).filter(Boolean);
    expect(remainingHosts).toEqual(['example.com']);
    expect(remainingHosts).not.toContain('other.com');
  });
});

describe('glob-resolved bespoke actions', () => {
  // Same fixture-building approach the 'cookie action, wired' block above
  // uses: a real Chromium-schema cookie SQLite database via the bundled
  // sqlite3.exe CLI, not a fake/hand-crafted file -- the dispatcher's
  // cookie branch calls into sqlite3.exe (via cookie.js's
  // detectCookieTable/execute) and a non-database stub would only prove
  // the plumbing, not the real path.
  async function makeChromiumCookieDb(filePath, rows) {
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    const values = rows.map(({ host }) => `('${host}', 'name', 'value')`).join(',');
    const sql = `CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT); INSERT INTO cookies (host_key, name, value) VALUES ${values};`;
    await execFileAsync(sqliteVacuum.sqlite3ExePath(), [filePath, sql]);
  }

  it('a wildcarded cookie action cleans every real profile folder, not just one', async () => {
    const profile1Dir = join(appDataDir, 'multi-profile-test', 'Default');
    const profile2Dir = join(appDataDir, 'multi-profile-test', 'Profile 1');
    await mkdir(profile1Dir, { recursive: true });
    await mkdir(profile2Dir, { recursive: true });

    await makeChromiumCookieDb(join(profile1Dir, 'Cookies'), [{ host: 'a.com' }]);
    await makeChromiumCookieDb(join(profile2Dir, 'Cookies'), [{ host: 'b.com' }]);

    const rule = {
      id: 'multi-profile-cookie-test', category: 'Test', name: 'Multi-profile cookie test',
      actions: [{ type: 'cookie', path: '%APPDATA%\\multi-profile-test\\*\\Cookies' }]
    };

    // Scan should also see both real profiles, not just one.
    const scanned = scanRule(rule);
    expect(scanned.present).toBe(true);
    expect(scanned.sizeBytes).toBeGreaterThan(0);

    const result = await executeRule(rule, { cookieKeepList: [] });

    // BOTH profiles' Cookies files should be gone -- proves the glob
    // resolved to two concrete paths, not just one (or a literal '*').
    expect(existsSync(join(profile1Dir, 'Cookies'))).toBe(false);
    expect(existsSync(join(profile2Dir, 'Cookies'))).toBe(false);
    expect(result.movedBytes).toBeGreaterThan(0);
  });

  it('a non-wildcarded bespoke action path is completely unaffected by this change', async () => {
    // Reuses the exact scenario from the 'cookie action, wired' describe
    // block above (a single, non-wildcarded path) to prove the glob-
    // resolution change is a pure addition: resolveGlob's own documented
    // behavior for a path with no `*` is to resolve to exactly itself, so
    // this single-profile case must behave identically to before.
    const filePath = join(appDataDir, 'Cookies');
    await makeChromiumCookieDb(filePath, [{ host: 'example.com' }, { host: 'other.com' }]);

    const rule = { id: 'cookie-exec-whole-single', category: 'Test', name: 'Cookie exec whole-file single test', actions: [{ type: 'cookie', path: '%APPDATA%\\Cookies' }] };

    const result = await executeRule(rule, { cookieKeepList: [] });

    expect(existsSync(filePath)).toBe(false);
    expect(result.movedBytes).toBeGreaterThan(0);
    expect(result.quarantineBatch).toBeTruthy();
  });
});

describe('phase D actions, wired', () => {
  // Same "reproduce the real fixture-building helper inline, not exported
  // from the action module's own test file" approach the cookie block
  // above already uses -- a real Chromium/Firefox-schema SQLite database
  // via the bundled sqlite3.exe CLI, not a fake/hand-crafted file, since
  // the dispatcher branch calls straight into the real action module.
  async function run(sql, filePath) {
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    await execFileAsync(sqliteVacuum.sqlite3ExePath(), [filePath, sql]);
  }
  async function query(sql, filePath) {
    const { execFile } = await import('node:child_process');
    const { promisify } = await import('node:util');
    const execFileAsync = promisify(execFile);
    const { stdout } = await execFileAsync(sqliteVacuum.sqlite3ExePath(), [filePath, sql]);
    return stdout.trim();
  }

  async function makeWebDataAutofillDb(filePath) {
    const padding = 'x'.repeat(200);
    const rows = Array.from({ length: 50 }, (_, i) => `('field${i}', '${padding}${i}', '${padding}${i}')`).join(',');
    await run(`CREATE TABLE autofill (name VARCHAR, value VARCHAR, value_lower VARCHAR); INSERT INTO autofill (name, value, value_lower) VALUES ${rows};`, filePath);
  }

  async function makeWebDataKeywordsDb(filePath) {
    const cols = 'id INTEGER PRIMARY KEY, short_name VARCHAR, keyword VARCHAR, favicon_url VARCHAR, originating_url VARCHAR, suggest_url VARCHAR, date_created INTEGER, usage_count INTEGER';
    const sql = `CREATE TABLE keywords (${cols});
      INSERT INTO keywords (id, short_name, keyword, favicon_url, originating_url, suggest_url, date_created, usage_count) VALUES
        (1, 'name', 'default-engine.com', '', '', '', 0, 5),
        (2, 'name', 'my-custom-search.com', '', '', '', 1700000000, 3);`;
    await run(sql, filePath);
  }

  async function makeHistoryDb(filePath) {
    const sql = `
      CREATE TABLE urls (id INTEGER PRIMARY KEY, url LONGVARCHAR, title LONGVARCHAR, visit_count INTEGER, typed_count INTEGER, last_visit_time INTEGER, hidden INTEGER);
      INSERT INTO urls VALUES (1, 'https://bookmarked.com', 'Kept', 1, 0, 1700000000, 0), (2, 'https://not-bookmarked.com', 'Gone', 1, 0, 1700000000, 0);
      CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER, visit_time INTEGER);
      INSERT INTO visits (id, url, visit_time) VALUES (1, 1, 1700000000), (2, 2, 1700000000);
    `;
    await run(sql, filePath);
  }

  function makeBookmarksJson(bookmarkedUrls) {
    return JSON.stringify({ roots: { bookmark_bar: { type: 'folder', children: bookmarkedUrls.map((url) => ({ type: 'url', url })) } } });
  }

  async function makePlacesUrlHistoryDb(filePath) {
    const sql = `
      CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, fk INTEGER);
      CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url LONGVARCHAR, rev_host LONGVARCHAR, title LONGVARCHAR, visit_count INTEGER, frecency INTEGER, last_visit_date INTEGER, favicon_id INTEGER);
      INSERT INTO moz_places (id, url, rev_host, title, visit_count, frecency) VALUES
        (1, 'https://bookmarked.com', 'moc.dekramkoob.', 'Kept', 5, 100),
        (2, 'https://not-bookmarked.com', 'moc.dekramkoobton.', 'Gone', 3, 50);
      INSERT INTO moz_bookmarks (id, fk) VALUES (1, 1);
      CREATE TABLE moz_historyvisits (id INTEGER PRIMARY KEY, place_id INTEGER);
      INSERT INTO moz_historyvisits (id, place_id) VALUES (1, 1), (2, 2);
    `;
    await run(sql, filePath);
  }

  async function makePlacesForFaviconsDb(filePath) {
    const sql = `
      CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, fk INTEGER);
      CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url LONGVARCHAR);
      INSERT INTO moz_places (id, url) VALUES (1, 'https://bookmarked.com/some/deep/page');
      INSERT INTO moz_bookmarks (id, fk) VALUES (1, 1);
    `;
    await run(sql, filePath);
  }

  async function makeFaviconsDb(filePath) {
    const sql = `
      CREATE TABLE moz_icons (id INTEGER PRIMARY KEY, icon_url LONGVARCHAR, data BLOB);
      INSERT INTO moz_icons (id, icon_url, data) VALUES (1, 'https://bookmarked.com/favicon.ico', x'01'), (2, 'https://not-bookmarked.com/favicon.ico', x'02');
      CREATE TABLE moz_pages_w_icons (id INTEGER PRIMARY KEY, page_url LONGVARCHAR);
      INSERT INTO moz_pages_w_icons (id, page_url) VALUES (1, 'https://bookmarked.com/some/deep/page'), (2, 'https://not-bookmarked.com/');
      CREATE TABLE moz_icons_to_pages (page_id INTEGER, icon_id INTEGER);
      INSERT INTO moz_icons_to_pages (page_id, icon_id) VALUES (1, 1), (2, 2);
    `;
    await run(sql, filePath);
  }

  it('scans and executes a chrome.autofill-only rule -- clears the real autofill table', async () => {
    const filePath = join(appDataDir, 'Web Data');
    await makeWebDataAutofillDb(filePath);

    const rule = { id: 'autofill-wired', category: 'Test', name: 'Autofill wired test', actions: [{ type: 'chrome.autofill', path: '%APPDATA%\\Web Data' }] };

    const scanned = scanRule(rule);
    expect(scanned.sizeBytes).toBeGreaterThan(0);
    expect(scanned.present).toBe(true);

    const result = await executeRule(rule);
    expect(result.movedBytes).toBeGreaterThan(0);
    expect(result.quarantineBatch).toBeTruthy();
    // Load-bearing: only the real chromeAutofill.execute() empties this
    // specific table -- a no-op dispatcher would leave all 50 rows intact.
    expect(await query('SELECT COUNT(*) FROM autofill;', filePath)).toBe('0');
  });

  it('scans and executes a chrome.keywords-only rule -- deletes only the user-added search engine', async () => {
    const filePath = join(appDataDir, 'Web Data');
    await makeWebDataKeywordsDb(filePath);

    const rule = { id: 'keywords-wired', category: 'Test', name: 'Keywords wired test', actions: [{ type: 'chrome.keywords', path: '%APPDATA%\\Web Data' }] };

    const scanned = scanRule(rule);
    expect(scanned.sizeBytes).toBeGreaterThan(0);
    expect(scanned.present).toBe(true);

    const result = await executeRule(rule);
    expect(result.quarantineBatch).toBeTruthy();
    // Load-bearing: proves the real chromeKeywords logic ran (date_created
    // predicate applied), not just that the dispatcher touched some file --
    // a no-op dispatcher would leave BOTH rows, and a naive "delete
    // everything" dispatcher would leave NEITHER.
    expect(await query('SELECT keyword, usage_count FROM keywords ORDER BY id;', filePath)).toBe('default-engine.com|0');
  });

  it('scans and executes a chrome.history-only rule -- preserves the bookmarked URL row', async () => {
    const filePath = join(appDataDir, 'History');
    await makeHistoryDb(filePath);
    await writeFile(join(appDataDir, 'Bookmarks'), makeBookmarksJson(['https://bookmarked.com']));

    const rule = { id: 'history-wired', category: 'Test', name: 'History wired test', actions: [{ type: 'chrome.history', path: '%APPDATA%\\History' }] };

    const scanned = scanRule(rule);
    expect(scanned.sizeBytes).toBeGreaterThan(0);
    expect(scanned.present).toBe(true);

    const result = await executeRule(rule);
    expect(result.quarantineBatch).toBeTruthy();
    // Load-bearing: this exact row surviving while the other is gone can
    // only happen if the real bookmark-preservation logic (reading
    // sibling Bookmarks JSON, WHERE url NOT IN (...)) actually ran --
    // a no-op dispatcher would leave both rows, a naive wipe would leave
    // neither.
    expect(await query('SELECT url FROM urls;', filePath)).toBe('https://bookmarked.com');
  });

  it('scans and executes a mozilla.url.history-only rule -- preserves the bookmarked place', async () => {
    const filePath = join(appDataDir, 'places.sqlite');
    await makePlacesUrlHistoryDb(filePath);

    const rule = { id: 'mozhistory-wired', category: 'Test', name: 'Mozilla history wired test', actions: [{ type: 'mozilla.url.history', path: '%APPDATA%\\places.sqlite' }] };

    const scanned = scanRule(rule);
    expect(scanned.sizeBytes).toBeGreaterThan(0);
    expect(scanned.present).toBe(true);

    const result = await executeRule(rule);
    expect(result.quarantineBatch).toBeTruthy();
    // Load-bearing: the bookmarked place's row surviving with visit_count
    // reset to 0 and frecency to -1 (the real UPDATE the action runs) can
    // only happen via the real LEFT JOIN moz_bookmarks logic -- a no-op
    // dispatcher would leave both places with their original counts.
    expect(await query('SELECT url, visit_count, frecency FROM moz_places ORDER BY url;', filePath)).toBe('https://bookmarked.com|0|-1');
  });

  it('scans and executes a mozilla.favicons-only rule -- keeps the bookmarked page, leaves the sibling places.sqlite untouched', async () => {
    const placesPath = join(appDataDir, 'places.sqlite');
    await makePlacesForFaviconsDb(placesPath);
    const filePath = join(appDataDir, 'favicons.sqlite');
    await makeFaviconsDb(filePath);
    const placesBefore = await readFile(placesPath);

    const rule = { id: 'favicons-wired', category: 'Test', name: 'Favicons wired test', actions: [{ type: 'mozilla.favicons', path: '%APPDATA%\\favicons.sqlite' }] };

    const scanned = scanRule(rule);
    expect(scanned.sizeBytes).toBeGreaterThan(0);
    expect(scanned.present).toBe(true);

    const result = await executeRule(rule);
    expect(result.quarantineBatch).toBeTruthy();
    // Load-bearing: this specific page_url surviving can only happen via
    // the real cross-file ATTACH DATABASE query against the sibling
    // places.sqlite -- a no-op dispatcher would leave both pages, and a
    // dispatcher that mixed up which file to check bookmarks against would
    // keep the wrong one.
    expect(await query('SELECT page_url FROM moz_pages_w_icons;', filePath)).toBe('https://bookmarked.com/some/deep/page');
    // The other half of the load-bearing check: places.sqlite itself must
    // be byte-for-byte untouched -- proves the dispatcher passed the
    // favicons path (not the places path) as the action's own target.
    const placesAfter = await readFile(placesPath);
    expect(placesAfter).toEqual(placesBefore);
  });
});

describe('game/launcher rules require their program to be installed', () => {
  it('carries requiresProgram matching the real registry display name for each of the 8 rules', () => {
    const byId = Object.fromEntries(loadCleanerRules().map((r) => [r.id, r.requiresProgram]));
    expect(byId.steam_cache).toBe('Steam');
    expect(byId.steam_shader_cache).toBe('Steam');
    expect(byId.steam_depot_cache).toBe('Steam');
    expect(byId.steam_logs).toBe('Steam');
    expect(byId.epic_games_cache).toBe('Epic Games Launcher');
    expect(byId.epic_crash_reports).toBe('Epic Games Launcher');
    expect(byId.riot_client_logs).toBe('Riot Client');
    expect(byId.league_of_legends_logs).toBe('League of Legends');
  });
});

describe('expandPath tokens', () => {
  // A token expandPath does not know stays in the string verbatim, so the
  // path never matches and the rule reports "not installed" rather than
  // "this rule is broken". Caught exactly that way: a Windows setup-logs
  // rule written with %WINDIR% measured 0 bytes while the folder held
  // 1.1 GB.
  it('expands both names for the Windows folder', () => {
    const windows = process.env.WINDIR || process.env.SYSTEMROOT;
    expect(expandPath('%WINDIR%\Panther')).toBe(`${windows}\Panther`);
    expect(expandPath('%SYSTEMROOT%\Panther')).toBe(`${windows}\Panther`);
  });

  it('leaves no known token unexpanded in any shipped rule', () => {
    // The general form of the same bug: any rule whose path still
    // contains a %TOKEN% after expansion can never match anything.
    for (const rule of loadCleanerRules()) {
      for (const path of allRulePaths(rule)) {
        expect(expandPath(path), `${rule.id}: ${path}`).not.toMatch(/%[A-Za-z_()0-9]+%/);
      }
    }
  });

  it('never hardcodes a bare drive letter -- %SYSTEMDRIVE% instead', () => {
    // Reported directly: Deep Clean showed "League of Legends" as
    // present on a device that never had it installed. That rule's own
    // path was the ONLY one in the whole file written as a literal
    // "C:\..." instead of "%SYSTEMDRIVE%\...", which every OTHER rule in
    // this file already gets right -- Windows can be installed on any
    // drive letter, and a rule that assumes C: either misses the real
    // installation on a machine where it isn't, or -- the reported
    // failure mode -- returns present:true against a leftover or
    // unrelated folder that happens to sit at that literal path on a
    // machine whose C: is not the system drive at all. A bare "X:\"
    // anywhere in the raw (pre-expandPath) string is the bug shape --
    // every legitimate path is rooted at a %TOKEN% instead, which never
    // itself contains a literal drive letter.
    for (const rule of loadCleanerRules()) {
      for (const path of allRulePaths(rule)) {
        expect(path, `${rule.id}: ${path}`).not.toMatch(/[A-Za-z]:\\/);
      }
    }
  });
});

describe('recursive ** glob segment', () => {
  async function put(root, rel, content) {
    const full = join(root, ...rel.split('/'));
    await mkdir(dirname(full), { recursive: true });
    await writeFile(full, content);
    return Buffer.byteLength(content);
  }

  it('matches zero, one and many directory levels, case-insensitively', async () => {
    const tree = join(appDataDir, 'rartest');
    const sizes = [
      await put(tree, 'a.tmp', 'aaaa'),
      await put(tree, 'sub/b.TMP', 'bbbbbb'),
      await put(tree, 'sub/deep/c.tmp', 'cc'),
      await put(tree, 'keep.txt', 'zzzzzzzz'),
      await put(tree, 'sub/keep.dat', 'yyyyyyyy')
    ];
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\rartest\\**\\*.tmp'] });
    expect(result.fileCount).toBe(3);
    expect(result.sizeBytes).toBe(sizes[0] + sizes[1] + sizes[2]);
    expect(result.present).toBe(true);
  });

  it('reports nothing when only non-matching files exist', async () => {
    const tree = join(appDataDir, 'rartest');
    await put(tree, 'keep.txt', 'zzzz');
    await put(tree, 'sub/keep.dat', 'yyyy');
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\rartest\\**\\*.tmp'] });
    expect(result.fileCount).toBe(0);
    expect(result.present).toBe(false);
  });

  it('a trailing ** counts every file under the folder exactly once', async () => {
    const tree = join(appDataDir, 'rartest');
    const sizes = [
      await put(tree, 'a.txt', 'aaaa'),
      await put(tree, 'sub/b.dat', 'bbbbbb'),
      await put(tree, 'sub/deep/c.tmp', 'cc')
    ];
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\rartest\\**'] });
    expect(result.fileCount).toBe(3);
    expect(result.sizeBytes).toBe(sizes.reduce((a, b) => a + b, 0));
  });

  it('does not follow a directory junction', async () => {
    const tree = join(appDataDir, 'rartest');
    const outside = await mkdtemp(join(tmpdir(), 'unrevo-cleaner-outside-'));
    try {
      await put(outside, 'x.tmp', 'xxxx');
      await put(tree, 'a.tmp', 'aa');
      fs.symlinkSync(outside, join(tree, 'link'), 'junction');
      const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\rartest\\**\\*.tmp'] });
      expect(result.fileCount).toBe(1);
    } finally {
      await rm(outside, { recursive: true, force: true });
    }
  });

  it('combines with a * segment', async () => {
    const vs = join(localAppDataDir, 'VirtualStore');
    const s1 = await put(vs, 'Program Files/WinRAR/a.tmp', 'aaaa');
    const s2 = await put(vs, 'Program Files (x86)/WinRAR/sub/b.tmp', 'bb');
    await put(vs, 'Program Files/WinRAR/keep.txt', 'zzzz');
    const result = scanRule({ id: 'rar', paths: ['%LOCALAPPDATA%\\VirtualStore\\Program Files*\\WinRAR\\**\\*.tmp'] });
    expect(result.fileCount).toBe(2);
    expect(result.sizeBytes).toBe(s1 + s2);
  });

  it('never counts a file twice when a matched directory is also descended into', async () => {
    const tree = join(appDataDir, 'dup');
    const size = await put(tree, 'odd.tmp/inner/x.tmp', 'xxxxx');
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\dup\\**\\*.tmp'] });
    expect(result.fileCount).toBe(1);
    expect(result.sizeBytes).toBe(size);
  });

  it('treats consecutive ** segments as one', async () => {
    const tree = join(appDataDir, 'dup');
    await put(tree, 'a.tmp', 'a');
    await put(tree, 'sub/b.tmp', 'bb');
    await put(tree, 'sub/deep/c.tmp', 'ccc');
    await put(tree, 'sub/keep.txt', 'k');
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\dup\\**\\**\\*.tmp'] });
    expect(result.fileCount).toBe(3);
    expect(result.sizeBytes).toBe(6);
  });

  it('a ** under a missing folder matches nothing and does not throw', () => {
    const result = scanRule({ id: 'rar', paths: ['%APPDATA%\\nonexistent\\**\\*.tmp'] });
    expect(result.fileCount).toBe(0);
    expect(result.present).toBe(false);
  });
});

describe('Windows Defender and WinRAR rules', () => {
  const rules = loadCleanerRules();
  const byId = id => rules.find(r => r.id === id);

  const expected = [
    ['defender_history', 'Windows Defender', false, false, true],
    ['defender_temp', 'Windows Defender', false, true, true],
    ['defender_quarantine', 'Windows Defender', true, false, false],
    ['defender_backup', 'Windows Defender', true, false, false],
    ['defender_logs', 'Windows Defender', false, true, true],
    ['winrar_history', 'WinRAR', false, false, true],
    ['winrar_temp', 'WinRAR', false, true, true]
  ];

  it.each(expected)('%s has the right category, risk and default', (id, category, risky, recommended, isSafe) => {
    const rule = byId(id);
    expect(rule, id).toBeDefined();
    expect(rule.category).toBe(category);
    expect(rule.risky ?? false).toBe(risky);
    if (!risky) expect(rule.risky).toBeUndefined();
    expect(rule.recommended).toBe(recommended);
    expect(rule.is_safe).toBe(isSafe);
    expect(rule.requiresProgram).toBeUndefined();
  });

  it('warns that clearing quarantine forfeits false-positive restores', () => {
    expect(byId('defender_quarantine').description).toMatch(/restor/i);
    expect(byId('defender_quarantine').description).toMatch(/false positive/i);
  });

  it('warns that clearing the definition backup removes the rollback', () => {
    expect(byId('defender_backup').description).toMatch(/roll back/i);
  });

  it('winrar_history clears exactly the expected keys and values', () => {
    const actions = byId('winrar_history').actions;
    expect(actions).toHaveLength(11);
    expect(actions.every(a => a.type === 'winreg')).toBe(true);
    const got = new Set(actions.map(a => `${a.key}|${a.value ?? ''}`));
    const want = new Set([
      'HKCU\\Software\\WinRAR\\ArcHistory|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\ArcName|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\ArcCmtName|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\ExtrPath|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\FindArcNames|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\FindNames|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\FindText|',
      'HKCU\\Software\\WinRAR\\DialogEditHistory\\WizArcName|',
      'HKCU\\Software\\WinRAR SFX|',
      'HKCU\\Software\\WinRAR\\General|LastFolder',
      'HKCU\\Software\\WinRAR\\General\\Info|CommentFile'
    ]);
    expect(got).toEqual(want);
  });

  it('winrar_temp only matches .tmp files in the three WinRAR locations', () => {
    const paths = byId('winrar_temp').paths;
    expect(paths).toHaveLength(3);
    const bases = ['%LOCALAPPDATA%\\VirtualStore\\Program Files*', '%PROGRAMFILES%', '%PROGRAMFILES(X86)%'];
    for (const base of bases) {
      const hit = paths.filter(p => p.startsWith(base) && p.endsWith('\\WinRAR\\**\\*.tmp'));
      expect(hit, base).toHaveLength(1);
    }
  });

  it('winrar_temp matches nested and upper-case .tmp files only', async () => {
    const pf = await mkdtemp(join(tmpdir(), 'unrevo-winrar-pf-'));
    try {
      process.env.ProgramFiles = pf;
      process.env['ProgramFiles(x86)'] = join(pf, 'x86-none');
      const rule = byId('winrar_temp');
      expect(scanRule(rule).present).toBe(false);
      await mkdir(join(pf, 'WinRAR', 'a', 'b'), { recursive: true });
      await writeFile(join(pf, 'WinRAR', 'a', 'b', 'x.tmp'), 'x');
      await writeFile(join(pf, 'WinRAR', 'top.TMP'), 'x');
      await writeFile(join(pf, 'WinRAR', 'keep.txt'), 'x');
      const result = scanRule(rule);
      expect(result.fileCount).toBe(2);
      expect(result.present).toBe(true);
    } finally {
      await rm(pf, { recursive: true, force: true });
    }
  });

  it('defender_history and defender_logs share only the intentional History.Log', () => {
    const a = new Set(byId('defender_history').paths);
    const shared = byId('defender_logs').paths.filter(p => a.has(p));
    expect(shared).toEqual(['%PROGRAMDATA%\\Microsoft\\Windows Defender\\Scans\\History\\Service\\History.Log']);
  });

  it('defender_temp covers the Defender logs and the update folder', () => {
    const paths = byId('defender_temp').paths;
    expect(paths).toContain('%WINDIR%\\Temp\\MpSigStub.log');
    expect(paths).toContain('%WINDIR%\\Temp\\MpCmdRun.log');
    expect(paths.some(p => p.endsWith('Definition Updates\\Updates'))).toBe(true);
  });
});

describe("Deep Clean removal mode ('delete' -- free the space now)", () => {
  const cacheRule = { id: 'discord_cache', name: 'Discord Cache', paths: ['%APPDATA%\\discord\\Cache'] };
  let dir;
  beforeEach(async () => {
    dir = join(appDataDir, 'discord', 'Cache');
    await mkdir(dir, { recursive: true });
  });

  it('deletes outright, reports the bytes as freed, and puts nothing in Quarantine', async () => {
    const file = join(dir, 'a.bin');
    await writeFile(file, '12345');
    const result = await executeRule(cacheRule, { removal: 'delete' });

    expect(existsSync(file)).toBe(false);
    expect(result.freedBytes).toBe(5);
    expect(result.movedBytes).toBe(0);
    expect(result.quarantineBatch).toBeUndefined();
    expect(result.recycled).toBeUndefined();
    expect(readdirSync(quarantineDir)).toEqual([]);
  });

  it('ignores autoQuarantine:false -- it means the Recycle Bin, and delete mode does not use it', async () => {
    const file = join(dir, 'a.bin');
    await writeFile(file, '12345');
    const result = await executeRule(cacheRule, { removal: 'delete', autoQuarantine: false });
    expect(existsSync(file)).toBe(false);
    expect(result.recycled).toBeUndefined();
    expect(result.freedBytes).toBe(5);
  });

  it('keeps the exclusion and recency guards: a held file survives and says why', async () => {
    const kept = join(dir, 'keep.bin');
    await writeFile(kept, '12345');
    const held = await executeRule(cacheRule, { removal: 'delete', excludeFolders: [dir] });
    expect(existsSync(kept)).toBe(true);
    expect(held.freedBytes).toBe(0);
    expect(held.skipped).toEqual([{ path: kept, reason: 'in an excluded folder' }]);

    const recent = await executeRule(cacheRule, { removal: 'delete', skipRecentHours: 24 });
    expect(existsSync(kept)).toBe(true); // just written
    expect(recent.skipped[0].reason).toMatch(/modified in the last 24 hours/);
  });

  it('reports a locked file as skipped and still deletes the free one', async () => {
    const lockedPath = join(dir, 'locked.bin');
    const freePath = join(dir, 'free.bin');
    await writeFile(lockedPath, '12345');
    await writeFile(freePath, '1234567890');
    const realOpen = fs.__actualPromises.open;
    fs.promises.open.mockImplementation((path, ...args) => {
      if (path === lockedPath) return Promise.reject(Object.assign(new Error('EBUSY'), { code: 'EBUSY' }));
      return realOpen(path, ...args);
    });

    const result = await executeRule(cacheRule, { removal: 'delete' });
    expect(existsSync(freePath)).toBe(false);
    expect(existsSync(lockedPath)).toBe(true);
    expect(result.freedBytes).toBe(10);
    expect(result.skipped.map((s) => s.path)).toEqual([lockedPath]);
  });

  it("never reaches into Prune's own Quarantine, even if a rule points at it", async () => {
    const inQuarantine = join(quarantineDir, 'batch1', 'file.bin');
    await mkdir(dirname(inQuarantine), { recursive: true });
    await writeFile(inQuarantine, '12345');
    const rule = { id: 'q', name: 'Q', paths: [quarantineDir] };
    const result = await executeRule(rule, { removal: 'delete' });
    expect(existsSync(inQuarantine)).toBe(true);
    expect(result.freedBytes).toBe(0);
  });

  it('leaves the default alone: without removal set, files still go to Quarantine', async () => {
    const file = join(dir, 'a.bin');
    await writeFile(file, '12345');
    const result = await executeRule(cacheRule, {});
    expect(result.freedBytes).toBe(0);
    expect(result.movedBytes).toBe(5);
    expect(result.quarantineBatch).toBeTruthy();
  });

  it('adds up real freed bytes across rules in the summary', async () => {
    await writeFile(join(dir, 'a.bin'), '12345');
    const summary = await executeRules(['discord_cache'], { removal: 'delete' });
    expect(summary.freedBytes).toBe(5);
    expect(summary.movedBytes).toBe(0);
  });
});

describe('the Deep scan rules', () => {
  const rules = loadCleanerRules();
  const deep = rules.filter((r) => r.category === 'Deep scan');
  const byId = (id) => rules.find((r) => r.id === id);

  it("mirror the standard five Windows options, and not the Linux-only sixth", () => {
    expect(deep.map((r) => r.id).sort()).toEqual([
      'deepscan_backup', 'deepscan_ds_store', 'deepscan_thumbs_db', 'deepscan_tmp', 'deepscan_vim_swap'
    ]);
  });

  it("use exactly the patterns the action module tests", () => {
    const patternsOf = (id) => byId(id).actions[0].patterns;
    expect(patternsOf('deepscan_backup')).toEqual(BACKUP);
    expect(patternsOf('deepscan_tmp')).toEqual(TMP);
    expect(patternsOf('deepscan_vim_swap')).toEqual(VIM_SWAP_USER);
    expect(patternsOf('deepscan_ds_store')).toEqual(DS_STORE);
    expect(patternsOf('deepscan_thumbs_db')).toEqual(THUMBS_DB);
  });

  it('recommend only the two that nothing on Windows needs', () => {
    expect(deep.filter((r) => r.recommended).map((r) => r.id).sort()).toEqual(['deepscan_ds_store', 'deepscan_thumbs_db']);
  });

  it('mark the ones that can hold the only copy of something as risky', () => {
    for (const id of ['deepscan_backup', 'deepscan_tmp', 'deepscan_vim_swap']) expect(byId(id).risky, id).toBe(true);
    for (const id of ['deepscan_ds_store', 'deepscan_thumbs_db']) expect(byId(id).risky, id).toBeUndefined();
  });

  it('count as present before any scan, so the list keeps them', () => {
    for (const rule of deep) expect(rulePathsExist(rule), rule.id).toBe(true);
  });

  it('are measured by the async scan against the profile, and only there', async () => {
    const file = join(localAppDataDir, 'projects', 'app', 'notes.bak');
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, '12345');
    const rule = byId('deepscan_backup');

    // The synchronous scan must not freeze the loop walking a profile.
    expect(scanRule(rule).sizeBytes).toBeNull();

    const result = await scanRuleAsync(rule);
    expect(result.sizeBytes).toBe(5);
    expect(result.fileCount).toBe(1);
    expect(result.present).toBe(true);
    expect(existsSync(file)).toBe(true); // a scan touches nothing
  });

  it('stream progress from the walk, tagged with the rule, and can be stopped', async () => {
    await mkdir(join(localAppDataDir, 'a', 'b'), { recursive: true });
    await writeFile(join(localAppDataDir, 'a', 'b', 'x.bak'), 'x');
    const progress = [];
    const seen = [];
    await scanRulesProgressively((item) => seen.push(item.id), {
      onProgress: (p) => progress.push(p),
      // every rule but the first deep one is irrelevant to this assertion
      limits: undefined
    });
    expect(seen).toContain('deepscan_backup');
    expect(progress.some((p) => p.id === 'deepscan_backup')).toBe(true);

    const controller = new AbortController();
    controller.abort();
    const result = await scanRulesProgressively(() => {}, { signal: controller.signal });
    expect(result.aborted).toBe(true);
  }, 60000);

  it('clean: Quarantine mode moves matches and counts them as moved', async () => {
    const file = join(localAppDataDir, 'old', 'draft.bak');
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, '12345');
    const past = new Date(Date.now() - 100 * 3600_000);
    await (await import('node:fs/promises')).utimes(file, past, past);

    const result = await executeRule(byId('deepscan_backup'), {});
    expect(existsSync(file)).toBe(false);
    expect(result.movedBytes).toBe(5);
    expect(result.freedBytes).toBe(0);
    expect(result.quarantineBatch).toBeTruthy();
  });

  it("clean: 'delete' mode deletes outright and counts real freed bytes", async () => {
    const file = join(localAppDataDir, 'old', 'draft.bak');
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, '12345');
    const result = await executeRule(byId('deepscan_backup'), { removal: 'delete' });
    expect(existsSync(file)).toBe(false);
    expect(result.freedBytes).toBe(5);
    expect(result.movedBytes).toBe(0);
  });

  it('clean: honours the recent-files guard', async () => {
    const file = join(localAppDataDir, 'fresh.bak');
    await writeFile(file, '12345'); // just written
    const result = await executeRule(byId('deepscan_backup'), { removal: 'delete', skipRecentHours: 24 });
    expect(existsSync(file)).toBe(true);
    expect(result.freedBytes).toBe(0);
    expect(result.skipped[0].reason).toMatch(/last 24 hours/);
  });
});
