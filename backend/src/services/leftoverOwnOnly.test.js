import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { buildRegistryScript, normalizeRegistryItems } from './registryLeftovers.js';
import { buildSearchPattern, nameTerms } from './leftoverPattern.js';
import { buildTokenPattern } from './leftoverMatch.js';
import { anchorDirectories } from './leftoverAnchors.js';
import { buildFootprints, footprintRefusal } from './leftoverProtection.js';
import { scanForLeftovers } from './leftoverScan.js';

/** A scan offers only what is the program's own. Uninstalling a printer tool
 * offered its maker's whole folder and Windows' own printing classes, and a
 * web app offered the browser's whole profile (all found 2026-12-25). */

vi.setConfig({ testTimeout: 120000 });
const run = promisify(execFile);
const onWindows = process.platform === 'win32';

/* ------------------------------------------------------- the registry sweep */

// Under Console, not Software: the sweep's own real passes must not see these.
const BASE = 'HKCU\\Console\\PruneFxOwn';
const MARK = 'PruneFxOwnMark7731';
const key = (path) => `${BASE}\\${path}`;
const psKey = (path) => key(path).replace('HKCU\\', 'HKCU:\\');
const reg = (args) => run('reg', args, { timeout: 15000 });
const addKey = (path) => reg(['add', key(path), '/f']);
const setDefault = (path, data) => reg(['add', key(path), '/ve', '/t', 'REG_SZ', '/d', data, '/f']);
const setValue = (path, name, data) => reg(['add', key(path), '/v', name, '/t', 'REG_SZ', '/d', data, '/f']);

async function sweep(fixture, name, publisher, words) {
  const named = buildSearchPattern(...nameTerms(name), publisher);
  const tokens = buildTokenPattern(words);
  const script = buildRegistryScript(tokens ? `${named}|${tokens}` : named, {
    advanced: true,
    classesPattern: named,
    ownPattern: buildSearchPattern(...nameTerms(name)),
    ownNames: nameTerms(name),
    softwareRoots: [psKey(`${fixture}\\SW`)],
    clsidRoots: [psKey(`${fixture}\\CLSID`)],
    registeredApplicationsRoots: [psKey(`${fixture}\\RA`)],
    runRoots: [psKey(`${fixture}\\RUN`)],
    appPathRoots: [psKey(`${fixture}\\AP`)]
  });
  const { stdout } = await run('powershell', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command', script], {
    timeout: 110000, maxBuffer: 32 * 1024 * 1024
  });
  const parsed = stdout.trim() ? JSON.parse(stdout.trim()) : [];
  const under = `\\PRUNEFXOWN\\${fixture.toUpperCase()}\\`;
  return normalizeRegistryItems(Array.isArray(parsed) ? parsed : [parsed]).filter((item) => item.path.toUpperCase().includes(under));
}

const inRoot = (items, root) => items.filter((item) => item.path.toUpperCase().split('\\').includes(root));
const leaves = (items) => items.map((item) => item.path.split('\\').pop()).sort();
const valueNames = (items) => items.map((item) => item.valueName).sort();

describe.skipIf(!onWindows)('the registry sweep offers only what is the program\'s own', () => {
  beforeAll(async () => { await reg(['delete', BASE, '/f']).catch(() => {}); });
  afterAll(async () => { await reg(['delete', BASE, '/f']).catch(() => {}); });

  it('searches COM classes and registered applications by the program\'s own name', async () => {
    const clsid = (n) => `comwords\\CLSID\\{AAAAAAAA-0000-0000-0000-00000000000${n}}`;
    await setDefault(clsid(1), 'Printer Extension Manager Class');
    await setDefault(clsid(2), 'Something');
    await setDefault(`${clsid(2)}\\InprocServer32`, 'D:\\Elsewhere\\printer\\x.dll');
    await setDefault(clsid(3), 'Nimbus Printer Assistant Preview');
    await setDefault(clsid(4), 'Nimbus Html Window');
    await setValue('comwords\\RA', 'Nimbus Mail', 'Software\\Clients\\Mail');
    await setValue('comwords\\RA', 'Other', 'Software\\Nimbus\\Windows\\Capabilities');
    await setValue('comwords\\RA', 'Viewer', 'Software\\Nimbus\\Nimbus Printer Assistant\\Capabilities');
    const items = await sweep('comwords', 'Nimbus Printer Assistant', 'Nimbus', ['nimbus', 'printer', 'assistant']);
    expect(leaves(inRoot(items, 'CLSID'))).toEqual(['{AAAAAAAA-0000-0000-0000-000000000003}']);
    expect(valueNames(inRoot(items, 'RA'))).toEqual(['Viewer']);
  });

  it('marks a COM class that Windows itself loads', async () => {
    const windows = process.env.SystemRoot;
    const clsid = (n) => `comwin\\CLSID\\{BBBBBBBB-0000-0000-0000-00000000000${n}}`;
    const servers = [
      `${windows}\\System32\\spool\\drivers\\x64\\3\\PrintConfig.dll`,
      '%SystemRoot%\\system32\\PrinterServicesAdapter.dll',
      'shell32.dll',
      `"${windows}\\System32\\some.exe" /Embedding`,
      // .NET is loaded by the same Windows file for everybody's classes: the
      // assembly it names says whose they are.
      'mscoree.dll',
      `${windows}\\System32\\mscoree.dll`,
      'D:\\Nimbus\\nimbus.dll',
      null,
      // A sync client's sidebar folder: its own, though Windows serves it.
      '%SYSTEMROOT%\\system32\\shell32.dll'
    ];
    for (const [i, server] of servers.entries()) {
      await setDefault(clsid(i + 1), `${MARK} class`);
      if (server) await setDefault(`${clsid(i + 1)}\\InprocServer32`, server);
    }
    await setValue(`${clsid(6)}\\InprocServer32`, 'Assembly', 'System.Drawing, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a');
    await setValue(clsid(9), 'System.IsPinnedToNamespaceTree', '1');
    const items = await sweep('comwin', MARK, '', []);
    const marked = inRoot(items, 'CLSID')
      .map((item) => [Number(item.path.slice(-2, -1)), item.ofWindows === true])
      .sort((a, b) => a[0] - b[0]);
    expect(marked).toEqual([[1, true], [2, true], [3, true], [4, true], [5, false], [6, true], [7, false], [8, false], [9, false]]);
  });

  it('lets one word count inside a vendor\'s key only where the vendor is the program\'s', async () => {
    for (const path of [
      'Microsoft\\Device Framework', 'Microsoft\\Nimbus Device Support', 'ODBC\\Drivers\\Nimbus Device Driver',
      'Elsewhere\\Device Store', 'Elsewhere\\Games\\Device Pack', 'Nimbus\\Device Cache', 'Nimbus\\Shared\\Device Logs'
    ]) await addKey(`undervendor\\SW\\${path}`);
    const items = await sweep('undervendor', 'Nimbus Device Support', 'Nimbus Inc.', ['nimbus', 'device']);
    expect(leaves(inRoot(items, 'SW'))).toEqual(['Device Cache', 'Device Logs', 'Nimbus', 'Nimbus Device Support']);
  });

  it('knows Microsoft leaves its own name off the keys it keeps under its own', async () => {
    for (const path of ['Nimbus Input', 'Input', 'Nimbus InputView']) await addKey(`undermicrosoft\\SW\\Microsoft\\${path}`);
    const items = await sweep('undermicrosoft', 'Microsoft Nimbus Input', '', []);
    expect(leaves(inRoot(items, 'SW'))).toEqual(['Nimbus Input']);
  });

  it('guesses neither another program\'s startup entry nor Windows\' own app path', async () => {
    await setValue('runwords\\RUN', 'Chat', 'C:\\Chat\\Update.exe --processStart Chat.exe');
    await setValue('runwords\\RUN', 'Nimbus Tray', 'D:\\Somewhere\\tray.exe');
    await setValue('runwords\\RUN', 'Helper', 'D:\\Nimbus Process\\helper.exe');
    await setDefault('runwords\\AP\\Process.exe', `${process.env.SystemRoot}\\System32\\process.exe`);
    await setDefault('runwords\\AP\\Nimbus.exe', 'D:\\Somewhere\\nimbus.exe');
    const items = await sweep('runwords', 'Nimbus Process', '', ['nimbus', 'process', 'processstart']);
    expect(valueNames(inRoot(items, 'RUN'))).toEqual(['Helper', 'Nimbus Tray']);
    const paths = inRoot(items, 'AP').map((item) => [item.path.split('\\').pop(), item.ofWindows === true]).sort();
    expect(paths).toEqual([['Nimbus.exe', false], ['Process.exe', true]]);
  });
});

/* ------------------------------------------------------ the program's folder */

describe.skipIf(!onWindows)('the program\'s own folder', () => {
  let root;
  const env = () => ({ ProgramFiles: root, SystemRoot: 'C:\\Windows', SystemDrive: 'C:' });

  beforeAll(() => {
    root = mkdtempSync(join(tmpdir(), 'prune-own-'));
    for (const folder of [
      'Canon\\IJPLM', 'Canon\\Quick Menu', 'Solo\\Tool', 'AMD\\Master\\bin', 'AMD\\Other', 'Acme\\1.2.3',
      'InstallShield\\{A}', 'InstallShield\\{B}', 'Browser\\User Data\\Default\\Web Applications\\_crx_a'
    ]) mkdirSync(join(root, folder), { recursive: true });
    writeFileSync(join(root, 'Acme', 'acme.exe'), '');
    writeFileSync(join(root, 'Browser', 'User Data', 'Default', 'Bookmarks'), '');
  });
  afterAll(() => rmSync(root, { recursive: true, force: true }));

  const found = (file) =>
    anchorDirectories({ uninstallString: `"${join(root, file)}" -R` }, { existing: true, env: env() });
  const own = (folder) => [join(root, folder)];

  it('is not its maker\'s', () => {
    expect(found('Canon\\IJPLM\\SETUP.EXE')).toEqual(own('Canon\\IJPLM'));
    expect(found('AMD\\Master\\bin\\u.exe'), 'bin is inside the program').toEqual(own('AMD\\Master'));
    expect(found('Acme\\1.2.3\\u.exe'), 'so is a version').toEqual(own('Acme'));
    expect(found('Solo\\Tool\\u.exe'), 'nothing else is in the maker\'s folder').toEqual(own('Solo'));
    expect(found('InstallShield\\{A}\\setup.exe'), 'everyone\'s installers are above it').toEqual(own('InstallShield\\{A}'));
    expect(found('Canon\\Gone\\u.exe'), 'a folder that is gone does not pass the claim up').toEqual([]);
  });

  it('is never the folder of the program that uninstalls it', () => {
    const profile = join(root, 'Browser', 'User Data', 'Default');
    const dirs = anchorDirectories({
      displayIcon: join(profile, 'Web Applications', '_crx_a', 'a.ico'),
      uninstallString: '"C:\\Program Files\\Browser\\Application\\b.exe" --uninstall-app-id=a'
    }, { env: env() });
    expect(dirs, 'not the profile, not the browser').toEqual([join(profile, 'Web Applications')]);
    expect(anchorDirectories({ uninstallString: 'C:\\Program Files\\Host\\host.exe steam://uninstall/1' }, { env: env() })).toEqual([]);
  });

  it('is kept from a sister program that shares it', () => {
    const sister = { name: 'Vendor Driver', uninstallString: '"C:\\Program Files\\Vendor\\Shared\\Core\\u.exe" /x' };
    const used = buildFootprints([sister], { env: { ProgramFiles: 'C:\\Program Files', SystemRoot: 'C:\\Windows' } });
    const refused = (path) => footprintRefusal(path, used, { certain: true }) !== null;
    expect(refused('C:\\Program Files\\Vendor\\Shared\\Core')).toBe(true);
    expect(refused('C:\\Program Files\\Vendor\\Shared')).toBe(true);
    expect(refused('C:\\Program Files\\Vendor\\Product')).toBe(false);
  });
});

/* -------------------------------------------- what the finished scan offers */

// An imported trace is the way to hand a Safe scan findings: they pass the
// same protections and tiering as anything the scan finds itself.
const offer = (trace, installed = [], publisher = 'Nimbus Inc.') => scanForLeftovers({
  name: 'Nimbus Printer Assistant', publisher, mode: 'safe', installedPrograms: installed,
  traceFindings: { imported: true, ...trace }
});
const HKLM = 'HKEY_LOCAL_MACHINE\\Software';

describe.skipIf(!onWindows)('the finished scan', () => {
  it('holds back a key of Windows however well its name fits', async () => {
    const entry = (id) => ({ path: `${HKLM}\\Classes\\CLSID\\{${id}}`, text: 'Nimbus Printer Assistant' });
    const out = await offer({ registry: [{ ...entry(1), ofWindows: true }, entry(2)] });
    expect(leaves(out.registryKeys.items)).toEqual(['{2}']);
    expect(out.registryKeys.items[0]).not.toHaveProperty('ofWindows');
    expect(out.registryKeys.protected).toBe(1);
  });

  it('keeps the maker\'s key while another of its programs is installed', async () => {
    const registry = [
      { path: `${HKLM}\\NIMBUS` },
      { path: `${HKLM}\\Nimbus\\Nimbus Printer Assistant` },
      { path: 'HKEY_CURRENT_USER\\Software\\Nimbus', anchored: true },
      { path: `${HKLM}\\RegisteredApplications`, valueName: 'nimbus' }
    ];
    const look = async (other) => {
      const out = await offer({ registry }, other ? [{ id: 'd', ...other }] : []);
      return [out.registryKeys.items.length, out.registryKeys.protected ?? 0];
    };
    expect(await look(null), 'nothing else of theirs is installed').toEqual([4, 0]);
    expect(await look({ name: 'Nimbusoft Editor', publisher: 'Nimbusoft' }), 'part of a word is another name').toEqual([4, 0]);
    expect(await look({ name: 'Driver', publisher: 'Nimbus Inc.' }), 'by its publisher').toEqual([3, 1]);
    expect(await look({ name: 'Nimbus TS300 series Printer Driver' }), 'or by its name').toEqual([3, 1]);
  });

  it('keeps the maker\'s folder while another of its programs is installed', async () => {
    const files = ['D:\\Data\\Nimbus', 'D:\\Data\\Nimbus Printer Assistant', 'D:\\Data\\Nimbus Cache'].map((path) => ({ path }));
    const out = await offer({ files }, [{ id: 'd', name: 'Driver', publisher: 'Nimbus Inc.' }]);
    expect(leaves(out.files.items)).toEqual(['Nimbus Cache', 'Nimbus Printer Assistant']);
    expect(out.files.protected).toBe(1);
  });

  it('never searches for "Microsoft" alone as a publisher', async () => {
    const base = mkdtempSync(join(tmpdir(), 'prune-ms-'));
    mkdirSync(join(base, 'Microsoft Things'));
    const look = async (publisher) => {
      const out = await scanForLeftovers({
        name: 'Build of Zephyr', publisher, mode: 'advanced', fileRoots: [{ path: base, depth: 2 }]
      });
      return out.files.items.filter((item) => item.path.startsWith(base)).length;
    };
    try {
      expect(await look('Microsoft')).toBe(0);
      expect(await look('Microsoft Things'), 'a longer name is a name').toBe(1);
    } finally {
      rmSync(base, { recursive: true, force: true });
    }
  });
});
