# Feature tests in Windows Sandbox

These press Prune's real buttons in a clean Windows, by the names it gives
screen readers, and then check the disk and the registry. What each one covers is
in [the feature checklist](../../../docs/FEATURE-CHECKLIST.md).

They delete, uninstall and change Windows settings, so run them only in the
Sandbox.

1. Turn on Windows Sandbox (Windows 11 Pro).
2. Build: `cargo build --release --workspace` in `native/`.
3. Put the 64-bit installers of Notepad++ and VLC in one folder. The uninstall
   tests use them.
4. Start:

   ```powershell
   powershell -ExecutionPolicy Bypass -File native\tools\sandbox\start.ps1 -Installers C:\path\to\installers
   ```

Each script runs once, in the order of its number, and writes
`out\<name>.txt` with a PASS or FAIL line for every check, and its screenshots
in `out\<name>\`. `SUMMARY` at the end says how many failed. To run one again,
delete its `.started` and `.done` files. `out` is writable from inside, so the
scripts can be changed while the Sandbox is open.

- `runner.ps1` starts the scripts, `lib.ps1` holds the helpers and `win.cs`
  drives Windows' own file dialogs and installers.
- After closing a Sandbox, wait a few minutes before opening the next one, or it
  may not start.
