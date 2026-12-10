//! Making an uninstaller run without a person at the keyboard
//! (`silentUninstall.test.js` + `silentUninstall.chromium.test.js`).
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::uninstall::silent::{
    InstallerKind as K, chromium_application_folder, detect_installer_kind, resolve_silent_command,
    silent_uninstall_command,
};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir() -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-silent-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
fn binary(path: &Path, signature: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut bytes = b"MZ".to_vec();
    bytes.extend([0u8; 64]);
    bytes.extend(signature.as_bytes());
    bytes.extend([0u8; 32]);
    fs::write(path, bytes).unwrap();
}
fn touch(path: &Path) {
    fs::write(path, b"").unwrap();
}
fn q(p: &Path) -> String {
    format!("\"{}\"", p.display())
}
fn cmd(u: &str, kind: K) -> String {
    silent_uninstall_command(u, None, kind, None)
}

// ------------------------------------------------------------- the command

#[test]
fn prefers_the_vendors_own_quiet_string_over_anything_inferred() {
    let u = r#""C:\Program Files\MCHOSE HUB\Uninstall MCHOSE HUB.exe""#;
    let quiet = r#""C:\Program Files\MCHOSE HUB\Uninstall MCHOSE HUB.exe" /allusers /S"#;
    assert_eq!(silent_uninstall_command(u, Some(quiet), K::Nsis, None), quiet);
}

#[test]
fn ignores_a_quiet_string_that_is_blank_or_whitespace() {
    assert_eq!(
        silent_uninstall_command("MsiExec.exe /X{GUID}", Some("   "), K::Msi, None),
        "MsiExec.exe /X{GUID} /qn /norestart"
    );
}

#[test]
fn msiexec_gets_quiet_and_no_restart_without_arguing_with_a_chosen_ui_level() {
    assert_eq!(cmd("MsiExec.exe /X{GUID}", K::Msi), "MsiExec.exe /X{GUID} /qn /norestart");
    assert_eq!(cmd("MsiExec.exe /X{GUID} /qb", K::Msi), "MsiExec.exe /X{GUID} /qb /norestart");
    assert_eq!(cmd("MsiExec.exe /X{GUID} /qn /norestart", K::Msi), "MsiExec.exe /X{GUID} /qn /norestart");
}

#[test]
fn swaps_the_install_verb_for_uninstall_before_going_silent() {
    assert_eq!(cmd("MsiExec.exe /I{GUID}", K::Msi), "MsiExec.exe /X{GUID} /qn /norestart");
    assert_eq!(
        cmd(r"C:\WINDOWS\system32\msiexec.exe /i{GUID}", K::Msi),
        r"C:\WINDOWS\system32\msiexec.exe /X{GUID} /qn /norestart"
    );
    assert_eq!(cmd("MsiExec.exe /X{GUID}", K::Msi), "MsiExec.exe /X{GUID} /qn /norestart");
}

#[test]
fn nsis_gets_a_capital_s_and_a_lowercase_one_does_not_count() {
    assert_eq!(cmd(r#""C:\App\uninst.exe""#, K::Nsis), r#""C:\App\uninst.exe" /S"#);
    assert_eq!(cmd(r#""C:\App\uninst.exe" /S"#, K::Nsis), r#""C:\App\uninst.exe" /S"#);
    assert_eq!(cmd(r#""C:\App\uninst.exe" /s"#, K::Nsis), r#""C:\App\uninst.exe" /s /S"#);
}

#[test]
fn squirrel_gets_dash_s_once() {
    assert_eq!(cmd(r#""C:\App\Update.exe" --uninstall"#, K::Squirrel), r#""C:\App\Update.exe" --uninstall -s"#);
    assert_eq!(cmd(r#""C:\App\Update.exe" --uninstall -s"#, K::Squirrel), r#""C:\App\Update.exe" --uninstall -s"#);
}

#[test]
fn changes_nothing_at_all_when_the_kind_is_unknown_or_the_command_is_empty() {
    let raw = r#""C:\Program Files\Odd\Uninstaller.exe" /u"#;
    assert_eq!(cmd(raw, K::Unknown), raw);
    assert_eq!(cmd("", K::Nsis), "");
}

#[test]
fn adds_each_ones_documented_switches_and_never_a_reboot() {
    assert_eq!(
        cmd(r#""C:\Program Files\Git\unins000.exe""#, K::Inno),
        r#""C:\Program Files\Git\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART"#
    );
    assert_eq!(cmd(r#""C:\PC\vc.exe"  /uninstall"#, K::Burn), r#""C:\PC\vc.exe"  /uninstall /quiet /norestart"#);
    assert_eq!(
        cmd(r#""C:\Program Files\7-Zip\Uninstall.exe""#, K::SevenZip),
        r#""C:\Program Files\7-Zip\Uninstall.exe" /S"#
    );
    assert_eq!(cmd(r"C:\Program Files\WinRAR\uninstall.exe", K::WinRar), r"C:\Program Files\WinRAR\uninstall.exe /S");
}

#[test]
fn leaves_a_quiet_level_the_entry_already_chose_and_only_adds_no_reboot() {
    assert_eq!(cmd(r#""C:\PC\b.exe" /uninstall /passive"#, K::Burn), r#""C:\PC\b.exe" /uninstall /passive /norestart"#);
    assert_eq!(
        cmd(r#""C:\PC\b.exe" -uninstall -quiet -norestart"#, K::Burn),
        r#""C:\PC\b.exe" -uninstall -quiet -norestart"#
    );
    assert_eq!(
        cmd(r#""C:\x\unins000.exe" /SILENT"#, K::Inno),
        r#""C:\x\unins000.exe" /SILENT /VERYSILENT /SUPPRESSMSGBOXES /NORESTART"#
    );
}

// ------------------------------------------------------------ the kind

#[test]
fn recognises_msiexec_and_squirrel_from_the_string_alone() {
    assert_eq!(detect_installer_kind("MsiExec.exe /X{GUID}"), K::Msi);
    assert_eq!(detect_installer_kind(r"C:\WINDOWS\system32\msiexec.exe /I{GUID}"), K::Msi);
    assert_eq!(detect_installer_kind(r#""C:\WINDOWS\system32\msiexec" /X{GUID}"#), K::Msi);
    assert_eq!(detect_installer_kind(r"C:\Tools\notmsiexec.exe /x"), K::Unknown);
    assert_eq!(detect_installer_kind(r#""C:\Users\x\AppData\Local\App\Update.exe" --uninstall"#), K::Squirrel);
}

#[test]
fn recognises_nsis_by_what_is_inside_the_uninstaller_not_its_name() {
    let d = dir();
    let exe = d.0.join("uninstall.exe");
    binary(&exe, "NullsoftInst");
    assert_eq!(detect_installer_kind(&q(&exe)), K::Nsis);
    binary(&exe, "");
    assert_eq!(detect_installer_kind(&q(&exe)), K::Unknown, "merely looks like NSIS");
    assert_eq!(detect_installer_kind(&q(&d.0.join("gone.exe"))), K::Unknown);
    assert_eq!(detect_installer_kind(""), K::Unknown);
}

#[test]
fn recognises_inno_only_with_every_piece_of_evidence() {
    let d = dir();
    let exe = d.0.join("unins000.exe");
    binary(&exe, "Inno Setup Setup Data");
    assert_eq!(detect_installer_kind(&q(&exe)), K::Unknown, "no .dat");
    touch(&d.0.join("unins000.dat"));
    assert_eq!(detect_installer_kind(&q(&exe)), K::Inno);
    let other = d.0.join("uninstall.exe");
    binary(&other, "Inno Setup");
    touch(&d.0.join("uninstall.dat"));
    assert_eq!(detect_installer_kind(&q(&other)), K::Unknown, "wrong name");
}

#[test]
fn recognises_a_burn_bundle_only_when_it_is_asked_to_uninstall() {
    let d = dir();
    let exe = d.0.join("VC_redist.x64.exe");
    binary(&exe, ".wixburn");
    assert_eq!(detect_installer_kind(&format!("{}  /uninstall", q(&exe))), K::Burn);
    assert_eq!(detect_installer_kind(&format!("{} -uninstall", q(&exe))), K::Burn);
    assert_eq!(detect_installer_kind(&q(&exe)), K::Unknown);
}

#[test]
fn recognises_7zip_and_winrar_only_beside_their_own_program_files() {
    let d = dir();
    let u = d.0.join("uninstall.exe");
    binary(&u, "7-Zip");
    assert_eq!(detect_installer_kind(&q(&u)), K::Unknown, "a string alone");
    touch(&d.0.join("7z.exe"));
    touch(&d.0.join("7z.dll"));
    assert_eq!(detect_installer_kind(&q(&u)), K::SevenZip);
    fs::remove_file(d.0.join("7z.exe")).unwrap();
    binary(&u, "WinRAR");
    assert_eq!(detect_installer_kind(&q(&u)), K::Unknown, "a string alone");
    touch(&d.0.join("WinRAR.exe"));
    assert_eq!(detect_installer_kind(&q(&u)), K::WinRar);
}

// -------------------------------------------------------------- Chromium

fn browser(d: &Dir, carries_switch: bool) -> PathBuf {
    let setup = d.0.join(r"BraveSoftware\Brave-Browser\Application\152.1.94.121\Installer\setup.exe");
    binary(&setup, if carries_switch { "force-uninstall" } else { "" });
    setup
}

#[test]
fn finds_the_application_folder_two_levels_above_setup() {
    let raw = r#""C:\Program Files\BraveSoftware\Brave-Browser\Application\152.1.94.121\Installer\setup.exe" --uninstall --system-level"#;
    assert_eq!(
        chromium_application_folder(raw).as_deref(),
        Some(r"c:\program files\bravesoftware\brave-browser\application")
    );
    let edge = r#""C:\Program Files (x86)\Microsoft\Edge\Application\152.0.4191.66\Installer\setup.exe" --uninstall --msedge --channel=stable --system-level"#;
    assert_eq!(chromium_application_folder(edge), None);
    assert_eq!(chromium_application_folder(r#""C:\x\Application\1\Installer\setup.exe" --uninstall-app-id=abc"#), None);
}

#[test]
fn recognises_a_chromium_browser_only_when_its_setup_carries_the_switch() {
    let d = dir();
    let setup = browser(&d, true);
    assert_eq!(detect_installer_kind(&format!("{} --uninstall --system-level", q(&setup))), K::Chromium);
    assert_eq!(
        detect_installer_kind(&format!("{} --uninstall --channel=stable --system-level --verbose-logging", q(&setup))),
        K::Chromium
    );
    assert_eq!(
        detect_installer_kind(&format!("{} --uninstall --msedge --channel=stable --system-level", q(&setup))),
        K::Unknown
    );
    assert_eq!(detect_installer_kind(&format!("{} --uninstall --msedgewebview --system-level", q(&setup))), K::Unknown);
    assert_eq!(detect_installer_kind(&format!("{} --system-level", q(&setup))), K::Unknown);
    assert_eq!(detect_installer_kind(&format!("{} --uninstall-app-id=abc --system-level", q(&setup))), K::Unknown);
    let d2 = dir();
    let plain = browser(&d2, false);
    assert_eq!(detect_installer_kind(&format!("{} --uninstall --system-level", q(&plain))), K::Unknown, "shape alone");
}

#[test]
fn is_not_confused_by_a_brave_web_app_which_delegates_to_brave_exe() {
    let d = dir();
    let brave = d.0.join(r"Application\brave.exe");
    binary(&brave, "force-uninstall");
    assert_eq!(
        detect_installer_kind(&format!("{} --profile-directory=Default --uninstall-app-id=abc", q(&brave))),
        K::Unknown
    );
}

#[test]
fn forces_the_uninstall_only_for_a_browser_known_not_to_be_running() {
    let raw = r#""C:\B\Application\1\Installer\setup.exe" --uninstall --system-level"#;
    let forced = silent_uninstall_command(raw, None, K::Chromium, Some(false));
    assert_eq!(forced, format!("{raw} --force-uninstall"));
    assert!(!forced.contains("delete-profile"), "browsing data is never touched");
    assert_eq!(silent_uninstall_command(raw, None, K::Chromium, Some(true)), raw);
    assert_eq!(silent_uninstall_command(raw, None, K::Chromium, None), raw, "not known counts as running");
    let already = format!("{raw} --force-uninstall");
    assert_eq!(silent_uninstall_command(&already, None, K::Chromium, Some(false)), already);
}

#[test]
fn passes_running_through_so_the_file_read_and_the_running_check_agree() {
    let d = dir();
    let u = format!("{} --uninstall --system-level", q(&browser(&d, true)));
    assert_eq!(resolve_silent_command(&u, None, Some(false)), format!("{u} --force-uninstall"));
    assert_eq!(resolve_silent_command(&u, None, Some(true)), u);
    assert_eq!(resolve_silent_command(&u, None, None), u);
    assert_eq!(resolve_silent_command(&u, Some("vendor /quiet"), Some(false)), "vendor /quiet");
}
