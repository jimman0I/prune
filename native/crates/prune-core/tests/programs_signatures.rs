//! Digital signatures, ported from 3.x's programSignatures.test.js and
//! checked against what 3.x's `/api/programs/signatures` returned (Windows'
//! own `Get-AuthenticodeSignature`) for the same files.

use std::collections::HashMap;

use prune_core::programs::model::{Program, SigStatus};
use prune_core::programs::signatures::*;

fn program(display_icon: Option<&str>, location: Option<&str>, uninstall: Option<&str>) -> Program {
    Program {
        id: "p".into(),
        name: "App".into(),
        display_icon: display_icon.map(Into::into),
        install_location: location.map(Into::into),
        uninstall_string: uninstall.map(Into::into),
        ..Program::default()
    }
}

#[test]
fn windows_own_tools_never_stand_for_a_program() {
    for tool in [
        r"C:\Windows\System32\notepad.exe",
        r"c:\windows\syswow64\x.exe",
        r"C:\a\MsiExec.exe",
        "rundll32.exe",
        r"C:\x\cmd.exe",
    ] {
        assert!(is_system_tool(tool), "{tool}");
    }
    assert!(!is_system_tool(r"C:\Program Files\App\app.exe"));
    // 3.x's pattern is written with backslashes only, so forward slashes are not Windows' own folder there either.
    assert!(!is_system_tool("C:/Windows/System32/notepad.exe"));
    assert!(!is_system_tool(r"C:\x\mycmd.exe"));
}

#[test]
fn the_file_is_the_vendors_icon_then_the_main_executable_then_the_uninstaller() {
    let none = |_: &str, _: &str| None;
    let main = |_: &str, _: &str| Some(r"C:\Apps\App\App.exe".to_owned());
    assert_eq!(
        signature_file_for(&program(Some(r"C:\Apps\App\icon.exe,0"), None, None), &none).as_deref(),
        Some(r"C:\Apps\App\icon.exe")
    );
    // An .ico is not a program file.
    assert_eq!(
        signature_file_for(&program(Some(r"C:\Apps\App\a.ico"), Some(r"C:\Apps\App"), None), &main).as_deref(),
        Some(r"C:\Apps\App\App.exe")
    );
    assert_eq!(
        signature_file_for(&program(None, None, Some(r#""C:\Apps\App\unins000.exe" /S"#)), &none).as_deref(),
        Some(r"C:\Apps\App\unins000.exe")
    );
    // A launcher's uninstall is a URL, and an MSI's is Windows' own tool.
    assert_eq!(
        signature_file_for(&program(None, None, Some(r#""C:\Steam\steam.exe" steam://uninstall/10"#)), &none),
        None
    );
    assert_eq!(signature_file_for(&program(None, None, Some("MsiExec.exe /X{A}")), &none), None);
    assert_eq!(signature_file_for(&program(Some(r"C:\Windows\System32\shell32.dll,3"), None, None), &none), None);
}

#[test]
fn windows_answers_become_valid_unsigned_or_broken_and_nothing_else() {
    assert_eq!(status_from_trust_result(0), Some(SigStatus::Valid));
    assert_eq!(status_from_trust_result(0x800B_0100_u32 as i32), Some(SigStatus::Unsigned));
    // Hash mismatch: the file changed after the vendor signed it.
    assert_eq!(status_from_trust_result(0x8009_6010_u32 as i32), Some(SigStatus::Broken));
    assert_eq!(status_from_trust_result(0x800B_0109_u32 as i32), Some(SigStatus::Broken));
    // A format Windows cannot sign, or an error reading it, is no answer.
    assert_eq!(status_from_trust_result(0x800B_0003_u32 as i32), None);
    assert_eq!(status_from_trust_result(5), None);
}

#[cfg(windows)]
mod windows_only {
    use super::*;

    #[test]
    fn a_windows_binary_is_valid_and_a_plain_file_is_not_signed() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        // notepad.exe: signed through the catalog or embedded, either way valid and Microsoft's.
        let signed = check_file(&format!(r"{system}\System32\notepad.exe")).expect("notepad is signed");
        assert_eq!(signed.status, SigStatus::Valid);
        assert!(signed.signer.as_deref().is_some_and(|s| s.contains("Microsoft")), "{:?}", signed.signer);

        let dir = std::env::temp_dir().join(format!("prune-sig-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let plain = dir.join("tool.exe");
        std::fs::write(&plain, b"MZ not really a program").unwrap();
        let answer = check_file(plain.to_str().unwrap());
        assert!(answer.as_ref().is_none_or(|a| a.status == SigStatus::Unsigned), "{answer:?}");
        assert!(check_file(r"C:\no\such.exe").is_none());
    }

    /// 3.x names the signer of a broken file too (`SignerCertificate` is set on a HashMismatch).
    #[test]
    fn a_changed_signed_file_is_broken_and_still_names_its_signer() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let dir = std::env::temp_dir().join(format!("prune-sig-broken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A file signed inside itself, so it is still signed once copied out of Windows' catalogs.
        let probe = dir.join("probe.exe");
        let source = [
            "explorer.exe",
            r"System32\OneDriveSetup.exe",
            r"System32\SecurityHealthSystray.exe",
            r"System32\SystemSettingsBroker.exe",
        ]
        .iter()
        .map(|f| format!(r"{system}\{f}"))
        .find(|f| {
            std::fs::copy(f, &probe).is_ok()
                && check_file(probe.to_str().unwrap()).is_some_and(|s| s.status == SigStatus::Valid)
        });
        let Some(source) = source else {
            eprintln!("no embedded-signature binary found to change; skipped");
            return;
        };
        let mut bytes = std::fs::read(&source).unwrap();
        bytes[1024] ^= 0xFF;
        let changed = dir.join("changed.exe");
        std::fs::write(&changed, bytes).unwrap();
        let answer = check_file(changed.to_str().unwrap()).expect("an answer");
        assert_eq!(answer.status, SigStatus::Broken, "{answer:?}");
        assert!(answer.signer.as_deref().is_some_and(|s| s.contains("Microsoft")), "{:?}", answer.signer);
    }

    #[test]
    #[ignore = "needs PRUNE_3X_DIR"]
    fn matches_3x_on_this_machine() {
        let dir = std::path::PathBuf::from(std::env::var_os("PRUNE_3X_DIR").expect("PRUNE_3X_DIR"));
        let theirs: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("signatures.json")).unwrap()).unwrap();
        let theirs = theirs["signatures"].as_object().unwrap();
        let programs = prune_core::programs::registry::list_installed_programs();
        let started = std::time::Instant::now();
        let ours = resolve_signatures(&programs, &mut HashMap::new());
        eprintln!("signatures: {} in {:?}", ours.len(), started.elapsed());

        let word = |s: SigStatus| match s {
            SigStatus::Valid => "valid",
            SigStatus::Unsigned => "unsigned",
            SigStatus::Broken => "broken",
        };
        let mut differ = Vec::new();
        for (id, t) in theirs {
            match ours.get(id) {
                Some(o)
                    if word(o.status) == t["status"].as_str().unwrap()
                        && o.signer.as_deref() == t["signer"].as_str() => {}
                other => differ.push(format!("{id}: 3.x {t} ours {:?}", other.map(|o| (word(o.status), &o.signer)))),
            }
        }
        // A program installed since 3.x's capture has no 3.x answer to compare with.
        for id in ours.keys().filter(|id| !theirs.contains_key(*id)) {
            eprintln!("{id}: not in the capture (installed since), ours {:?}", ours[id]);
        }
        eprintln!("{} of {} differ:\n{}", differ.len(), theirs.len(), differ.join("\n"));
        assert!(differ.is_empty(), "{} signature answers differ from Get-AuthenticodeSignature", differ.len());
    }
}
