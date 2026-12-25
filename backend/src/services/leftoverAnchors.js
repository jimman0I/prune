import { existsSync, readdirSync } from 'node:fs';
import { permanentDeletionRefusal } from './leftoverRemoval.js';
import { anchorFoldersFromCommand, osComponentRefusal } from './leftoverProtection.js';

/** The folders a program itself says are its own.
 *
 * A name match is a guess; the install location the program registered is a
 * statement. Everything under it is that program's, which is why the Safe
 * scan reports nothing else and why the other modes tier it as certain.
 *
 * Three things the program wrote down point at its folder: the
 * InstallLocation it registered, the folder its DisplayIcon lives in, and
 * the folder of its UninstallString. The last two matter because most
 * installers register no InstallLocation at all -- but they do register an
 * uninstaller and an icon, and those sit in the program's own folder.
 *
 * The values arrive from the registry (via the program list) and from the
 * request body, so they are treated as untrusted: only a full path, never
 * somewhere permanentDeletionRefusal would not let be deleted -- Windows, a
 * whole drive, Program Files itself, the profile folders -- and never a
 * Windows or Microsoft component. A registry value (or a request) naming
 * C:\Windows therefore anchors nothing. */
function cleanDirectory(value) {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim().replace(/^"+|"+$/g, '').replace(/[\\/]+$/, '');
  if (!/^[a-z]:[\\/]/i.test(trimmed) && !/^[\\/]{2}[^\\/]/.test(trimmed)) return null;
  if (permanentDeletionRefusal(trimmed)) return null;
  if (osComponentRefusal(trimmed)) return null;
  return trimmed;
}

/** A folder inside a program's own, by its name: `bin`, `Installer`, `1.2.3`. */
const INNER_FOLDERS = new Set([
  'app', 'application', 'bin', 'bin32', 'bin64', 'client', 'current', 'data', 'files', 'install', 'installer', 'lib',
  'program', 'resources', 'setup', 'tools', 'uninst', 'uninstall', 'uninstaller', 'versions', 'win32', 'x64', 'x86'
]);

function isInnerFolder(name) {
  const plain = name.toLowerCase().replace(/^_+/, '');
  return INNER_FOLDERS.has(plain) || plain.startsWith('version-') || /^\d[\d.]*$/.test(plain.replace(/^app-/, '').replace(/^v/, ''));
}

/** Whether a folder holds nothing besides `child`. One that cannot be read
 * may hold anything. */
function holdsOnly(folder, child) {
  try {
    return readdirSync(folder).every((name) => name.toLowerCase() === child.toLowerCase());
  } catch (err) {
    return err.code === 'ENOENT';
  }
}

/** The uninstall hands off to another program: a URL scheme
 * (`steam://uninstall/1`) or an argument naming one app inside a host
 * (`--uninstall-app-id=`). The folder of that command is the host's. */
export function delegates(uninstall) {
  const text = String(uninstall || '');
  return /(^|[^a-z0-9+.-])[a-z][a-z0-9+.-]*:\/\//i.test(text) || /--uninstall-app(-id)?=/i.test(text);
}

/** The program's own folder, from the one its file is in up to the first one
 * under a programs root. That first one is often the maker's (`Canon\IJPLM`,
 * `AMD\RyzenMaster\bin`) and holds things no installed program answers for,
 * so it is only taken when nothing else is in it. */
function ownFolder(command, env) {
  const folders = anchorFoldersFromCommand(command, { env });
  if (!folders) return null;
  const top = folders.root;
  let { dir } = folders;
  while (dir.length > top.length) {
    const [, parent, name] = /^(.*)[\\/]([^\\/]*)$/.exec(dir.replace(/[\\/]+$/, ''));
    if (!isInnerFolder(name) && !holdsOnly(parent, name)) break;
    dir = parent.replace(/[\\/]+$/, '');
  }
  return dir.length <= top.length ? top : dir;
}

/** The authoritative folders for one program. `existing: true` keeps only
 * those that are still on disk -- what a scan wants, since a folder that is
 * gone is not a leftover. */
export function anchorDirectories(anchors, { existing = false, env = process.env } = {}) {
  const found = [];
  const add = (value) => {
    const dir = cleanDirectory(value);
    if (!dir) return;
    if (found.some((known) => known.toLowerCase() === dir.toLowerCase())) return;
    if (existing && !existsSync(dir)) return;
    found.push(dir);
  };
  add(anchors?.installLocation);
  add(ownFolder(anchors?.displayIcon, env));
  if (!delegates(anchors?.uninstallString)) add(ownFolder(anchors?.uninstallString, env));
  return found;
}

/** Where UAC file virtualization would have put this program's writes.
 *
 * An unelevated program that writes into its own folder under Program Files
 * or ProgramData has the write silently redirected to a per-user copy under
 * LocalAppData\VirtualStore, mirroring the path without the drive. The
 * program's uninstaller works on the real folder and never sees the copy, so
 * it is left behind -- and, being a mirror of the program's own folder, it is
 * as certain a leftover as that folder. Only the system drive is virtualized,
 * and only a folder BELOW one of those roots: mirroring a root itself would
 * name the whole VirtualStore subtree. */
export function virtualStoreMirrors(dirs, env = process.env) {
  const local = env?.LOCALAPPDATA;
  if (!local) return [];
  const systemDrive = String(env?.SystemDrive || 'C:').toLowerCase();
  const roots = [env?.ProgramFiles, env?.['ProgramFiles(x86)'], env?.ProgramData]
    .filter(Boolean)
    .map((root) => String(root).replace(/[\\/]+$/, '').toLowerCase());
  const mirrors = [];
  for (const dir of dirs || []) {
    const clean = String(dir).replace(/[\\/]+$/, '');
    const lower = clean.toLowerCase();
    if (!lower.startsWith(`${systemDrive}\\`)) continue;
    if (!roots.some((root) => lower.startsWith(`${root}\\`))) continue;
    mirrors.push(`${local.replace(/[\\/]+$/, '')}\\VirtualStore\\${clean.slice(systemDrive.length + 1)}`);
  }
  return mirrors;
}
