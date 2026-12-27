/* The installer of Prune 4: 3.x's own, around another program.
 *
 * Everything that decides whether an installed 3.x is replaced in place comes from
 * electron/electron-builder.config.cjs unchanged: the app id (its uninstall entry is
 * made from it), the product and publisher names, the file names the updater looks
 * for, both install modes, the 40 languages and build/installer.nsh (all but its
 * page about updates, which Prune 4 asks at its first start). The old
 * version's own uninstaller removes the Electron files before the new ones are
 * written.
 *
 * What differs: the folder is ready-made (build.mjs passes it as --prepackaged), so
 * nothing here packs an app, and the version is the workspace's in Cargo.toml. */
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const three = require('../../electron/electron-builder.config.cjs');

const cargo = readFileSync(join(__dirname, '..', 'Cargo.toml'), 'utf8');
const version = /^\[workspace\.package\][^[]*?^version = "([^"]+)"/ms.exec(cargo)?.[1];
if (!version) throw new Error('No version in native/Cargo.toml.');

const { files, extraResources, extraFiles, ...kept } = three;

module.exports = {
  ...kept,
  directories: { output: '../native/target/installer/dist' },
  extraMetadata: { version },
  // elevate.exe was for electron-updater. Prune asks Windows itself.
  // installer.nsh is 3.x's, without its page about updates (./installer.nsh).
  nsis: { ...three.nsis, packElevateHelper: false, include: join(__dirname, 'installer.nsh') }
};
