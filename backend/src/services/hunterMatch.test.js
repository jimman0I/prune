import { describe, it, expect } from 'vitest';
import { matchHunted, endProcessRefusal, parseHunterOutput } from './hunterMatch.js';

const ENV = { SystemRoot: 'C:\\Windows', ProgramFiles: 'C:\\Program Files', 'ProgramFiles(x86)': 'C:\\Program Files (x86)', ProgramData: 'C:\\ProgramData', LOCALAPPDATA: 'C:\\Users\\me\\AppData\\Local', APPDATA: 'C:\\Users\\me\\AppData\\Roaming' };

const programs = [
  { id: 'steam', name: 'Steam', installLocation: 'C:\\Program Files (x86)\\Steam' },
  { id: 'app', name: 'App', installLocation: 'C:\\Program Files\\App' },
  { id: 'appx', name: 'App Extras', installLocation: 'C:\\Program Files\\App\\Extras' },
  { id: 'icon', name: 'By Icon', displayIcon: '"D:\\Tools\\byicon\\byicon.exe",0', uninstallString: '"D:\\Tools\\byicon\\unins000.exe"' },
  { id: 'none', name: 'No Info' }
];
const startup = [
  { id: 'run:user:k:steam', name: 'Steam', executable: 'C:\\Program Files (x86)\\Steam\\steam.exe', enabled: true },
  { id: 'run:user:k:other', name: 'Other', executable: 'C:\\Other\\other.exe', enabled: false }
];

describe('matchHunted', () => {
  it('finds the program whose install folder holds the clicked executable', () => {
    const m = matchHunted({ exePath: 'C:\\Program Files (x86)\\Steam\\bin\\cef\\steamwebhelper.exe' }, { programs, startupItems: startup, env: ENV });
    expect(m.program.id).toBe('steam');
  });

  it('prefers the most specific folder when programs nest', () => {
    const m = matchHunted({ exePath: 'C:\\Program Files\\App\\Extras\\x.exe' }, { programs, startupItems: [], env: ENV });
    expect(m.program.id).toBe('appx');
    expect(matchHunted({ exePath: 'C:\\Program Files\\App\\app.exe' }, { programs, startupItems: [], env: ENV }).program.id).toBe('app');
  });

  it('does not match a folder that merely shares a prefix', () => {
    expect(matchHunted({ exePath: 'C:\\Program Files\\AppleThing\\x.exe' }, { programs, startupItems: [], env: ENV }).program).toBeNull();
  });

  it('finds a program with no install location by the folders of its icon and uninstaller', () => {
    expect(matchHunted({ exePath: 'D:\\Tools\\byicon\\byicon.exe' }, { programs, startupItems: [], env: ENV }).program.id).toBe('icon');
  });

  it('is case- and slash-insensitive', () => {
    expect(matchHunted({ exePath: 'c:/program files/app/APP.EXE' }, { programs, startupItems: [], env: ENV }).program.id).toBe('app');
  });

  it('finds nothing for something that is not an installed program, and never matches Windows', () => {
    expect(matchHunted({ exePath: 'C:\\Windows\\System32\\notepad.exe' }, { programs, startupItems: [], env: ENV }).program).toBeNull();
    expect(matchHunted({ exePath: null }, { programs, startupItems: [], env: ENV }).program).toBeNull();
  });

  it('lists the startup entries that launch the executable', () => {
    const m = matchHunted({ exePath: 'C:\\Program Files (x86)\\Steam\\steam.exe' }, { programs, startupItems: startup, env: ENV });
    expect(m.startupItems.map((s) => s.id)).toEqual(['run:user:k:steam']);
    expect(m.startupItems[0]).toMatchObject({ name: 'Steam', enabled: true });
  });

  it('finds startup entries even when no installed program matches', () => {
    const m = matchHunted({ exePath: 'C:\\Other\\other.exe' }, { programs, startupItems: startup, env: ENV });
    expect(m.program).toBeNull();
    expect(m.startupItems.map((s) => s.name)).toEqual(['Other']);
  });

  it('matches a Store app by its package folder', () => {
    const store = [{ id: 'store:1', name: 'Paint', source: 'store', installLocation: 'C:\\Program Files\\WindowsApps\\Microsoft.Paint_1.0_x64__abc' }];
    const m = matchHunted({ exePath: 'C:\\Program Files\\WindowsApps\\Microsoft.Paint_1.0_x64__abc\\PaintApp.exe' }, { programs, storeApps: store, startupItems: [], env: ENV });
    expect(m.program.name).toBe('Paint');
    expect(m.program.source).toBe('store');
  });
});

describe('matchHunted when a launcher is every game\'s uninstaller', () => {
  // Found live (2026-12-21) dropping steam.exe on Prune's Applications screen:
  // it offered to uninstall Warframe. Every Steam game's uninstall command is
  // `steam.exe steam://uninstall/<id>`, so each game "owns" Steam's folder as
  // much as Steam does, and the first one in the list won the tie.
  const steam = { id: 'steam', name: 'Steam', installLocation: 'C:\\Program Files (x86)\\Steam' };
  const game = (id, location) => ({
    id, name: id, installLocation: location,
    uninstallString: '"C:\\Program Files (x86)\\Steam\\steam.exe" steam://uninstall/230410'
  });
  const warframe = game('warframe', 'C:\\Program Files (x86)\\Steam\\steamapps\\common\\Warframe');
  const exe = 'C:\\Program Files (x86)\\Steam\\steam.exe';

  it('gives the launcher\'s own program file to the launcher, whatever order the list is in', () => {
    for (const list of [[warframe, steam], [steam, warframe], [game('a', null), warframe, steam, game('b', null)]]) {
      expect(matchHunted({ exePath: exe }, { programs: list, env: ENV }).program.id).toBe('steam');
    }
  });

  it('still gives a game its own files, which sit in a deeper folder', () => {
    const m = matchHunted({ exePath: 'C:\\Program Files (x86)\\Steam\\steamapps\\common\\Warframe\\Warframe.x64.exe' }, { programs: [steam, warframe], env: ENV });
    expect(m.program.id).toBe('warframe');
  });

  it('does the same when Steam registers no InstallLocation, as on a real PC (icon and uninstall.exe only)', () => {
    const registered = { id: 'steam', name: 'Steam', displayIcon: 'C:\\Program Files (x86)\\Steam\\uninstall.exe', uninstallString: 'C:\\Program Files (x86)\\Steam\\uninstall.exe' };
    const noLocation = (id) => ({
      id, name: id, displayIcon: 'C:\\Program Files (x86)\\Steam\\steam\\games\\abc.ico',
      uninstallString: '"C:\\Program Files (x86)\\Steam\\steam.exe" steam://uninstall/230410'
    });
    for (const list of [[noLocation('Warframe'), registered], [registered, noLocation('Warframe')], [noLocation('A'), noLocation('B'), registered]]) {
      expect(matchHunted({ exePath: exe }, { programs: list, env: ENV }).program.id).toBe('steam');
    }
  });

  it('with no program registering that folder as its location, falls back to the first that names it', () => {
    const m = matchHunted({ exePath: exe }, { programs: [game('first', null), game('second', null)], env: ENV });
    expect(m.program.id).toBe('first');
  });
});

describe('endProcessRefusal', () => {
  const self = { pid: 100, ppid: 99, execPath: 'C:\\Users\\me\\AppData\\Local\\Programs\\Prune\\Prune.exe' };
  it('refuses Prune itself, in any of its processes', () => {
    expect(endProcessRefusal({ pid: 100, exePath: 'C:\\x.exe' }, { self, env: ENV })).toMatch(/Prune/);
    expect(endProcessRefusal({ pid: 99, exePath: 'C:\\x.exe' }, { self, env: ENV })).toMatch(/Prune/);
    expect(endProcessRefusal({ pid: 7, exePath: self.execPath }, { self, env: ENV })).toMatch(/Prune/);
  });

  it('refuses Windows\' own processes and anything without a known path', () => {
    expect(endProcessRefusal({ pid: 7, exePath: 'C:\\Windows\\System32\\csrss.exe' }, { self, env: ENV })).toMatch(/Windows/);
    expect(endProcessRefusal({ pid: 7, exePath: null }, { self, env: ENV })).toBeTruthy();
    expect(endProcessRefusal({ pid: 0, exePath: 'C:\\a.exe' }, { self, env: ENV })).toBeTruthy();
    expect(endProcessRefusal({ pid: 4, exePath: 'C:\\a.exe' }, { self, env: ENV })).toBeTruthy();
  });

  it('allows an ordinary program', () => {
    expect(endProcessRefusal({ pid: 7, exePath: 'D:\\Games\\Thing\\thing.exe' }, { self, env: ENV })).toBeNull();
  });
});

describe('parseHunterOutput', () => {
  it('reads a picked window', () => {
    expect(parseHunterOutput('{"status":"picked","pid":42,"exePath":"C:\\\\a\\\\b.exe","name":"b.exe","title":"B"}'))
      .toEqual({ status: 'picked', pid: 42, exePath: 'C:\\a\\b.exe', name: 'b.exe', title: 'B' });
  });

  it('reads "nothing identifiable there" (desktop, taskbar, no window)', () => {
    expect(parseHunterOutput('{"status":"nothing"}')).toEqual({ status: 'nothing' });
  });

  it('reads a window whose program could not be read, keeping the pid and name it has', () => {
    expect(parseHunterOutput('{"status":"unreadable","pid":900,"name":"secure.exe"}'))
      .toEqual({ status: 'unreadable', pid: 900, name: 'secure.exe' });
    expect(parseHunterOutput('{"status":"unreadable"}')).toEqual({ status: 'unreadable', pid: null, name: null });
  });

  it('a pick that came back with no executable path is unreadable, not a program', () => {
    expect(parseHunterOutput('{"status":"picked","pid":900,"exePath":null,"name":"System"}'))
      .toEqual({ status: 'unreadable', pid: 900, name: 'System' });
  });

  it('no longer reads cancelled or timed out -- the backend never ends a hunt, the crosshair does', () => {
    expect(parseHunterOutput('{"status":"cancelled"}').status).toBe('failed');
    expect(parseHunterOutput('{"status":"timeout"}').status).toBe('failed');
  });

  it('treats garbage, or a pick with no usable pid, as a failure', () => {
    for (const bad of ['', 'nope', '{"status":"picked"}', '{"status":"picked","pid":-1}', '{"status":"weird"}']) {
      expect(parseHunterOutput(bad).status, bad).toBe('failed');
    }
  });
});
