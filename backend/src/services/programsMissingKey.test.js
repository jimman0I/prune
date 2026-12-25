// An account that never installed anything for itself has no per-user Uninstall
// key. PowerShell then ends with exit code 1 although it read the other keys,
// and the whole list was thrown away. Real PowerShell, keys of this test's own.
import { describe, it, expect, beforeAll, afterAll } from 'vitest';
import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { runPowerShellJson, runPowerShellText } from './powershell.js';
import { enumerateScript } from './programs.js';
import { regQueryScript, parseRegQueryOutput } from './programsRegFallback.js';

const root = `Software\\PruneTest-${randomBytes(4).toString('hex')}`;
const reg = (...args) => execFileSync('reg.exe', args, { windowsHide: true, stdio: 'ignore' });

describe.runIf(process.platform === 'win32')('the program list when one key is not there', () => {
  beforeAll(() => reg('add', `HKCU\\${root}\\Uninstall\\Nimbus`, '/v', 'DisplayName', '/d', 'Nimbus Notes', '/f'));
  afterAll(() => reg('delete', `HKCU\\${root}`, '/f'));

  it('still lists what the other keys hold', async () => {
    const raw = await runPowerShellJson(enumerateScript([`HKCU:\\${root}\\Uninstall\\*`, `HKCU:\\${root}\\Missing\\*`]));
    expect([raw].flat().map((p) => p.name)).toEqual(['Nimbus Notes']);
  }, 60_000);

  it('the backup reader does too', async () => {
    const text = await runPowerShellText(regQueryScript([`HKCU\\${root}\\Uninstall`, `HKCU\\${root}\\Missing`]));
    expect(parseRegQueryOutput(text).map((p) => p.name)).toEqual(['Nimbus Notes']);
  }, 60_000);
});
