//! Digital signatures, ported from 3.x's programSignatures.test.js and
//! checked against what 3.x's `/api/programs/signatures` returned (Windows'
//! own `Get-AuthenticodeSignature`) for the same files.

#[path = "support/gone.rs"]
mod gone;

use std::collections::HashMap;

use prune_core::programs::model::{Program, SigStatus, Signature};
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
    // The table of Windows PowerShell 5.1's Get-AuthenticodeSignature, read off
    // its own Signature(string, uint) constructor.
    assert_eq!(status_from_trust_result(0), Some(SigStatus::Valid));
    assert_eq!(status_from_trust_result(0x800B_0100_u32 as i32), Some(SigStatus::Unsigned));
    // Hash mismatch (the file changed after the vendor signed it), a bad message, an explicit distrust.
    assert_eq!(status_from_trust_result(0x8009_6010_u32 as i32), Some(SigStatus::Broken));
    assert_eq!(status_from_trust_result(0x8009_200D_u32 as i32), Some(SigStatus::Broken));
    assert_eq!(status_from_trust_result(0x800B_0111_u32 as i32), Some(SigStatus::Broken));
    // PowerShell calls each of these UnknownError (or NotSupportedFileFormat), so 3.x said nothing and so do we.
    for none in
        [0x800B_0004_u32, 0x800B_0109, 0x800B_010A, 0x800B_010D, 0x800B_0101, 0x800B_0003, 0x800B_0001, 0x8009_6019]
    {
        assert_eq!(status_from_trust_result(none as i32), None, "{none:08X}");
    }
    assert_eq!(status_from_trust_result(5), None);
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("prune-sig-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    dir
}

fn vendor() -> Signature {
    Signature { status: SigStatus::Valid, signer: Some("Vendor".into()) }
}

#[test]
fn a_shared_file_is_asked_about_once_and_remembered_until_it_changes() {
    use std::sync::Mutex;
    let dir = temp_dir("shared");
    let exe = dir.join("app.exe");
    std::fs::write(&exe, "v1").unwrap();
    let exe_text = exe.to_str().unwrap().to_owned();
    let programs = [
        Program {
            id: "a".into(),
            name: "A".into(),
            uninstall_string: Some(format!("\"{exe_text}\"")),
            ..Program::default()
        },
        Program {
            id: "b".into(),
            name: "B".into(),
            uninstall_string: Some(format!("\"{exe_text}\" /x")),
            ..Program::default()
        },
    ];
    let asked = Mutex::new(Vec::new());
    let check = |file: &str| {
        asked.lock().unwrap().push(file.to_owned());
        Some(vendor())
    };
    let none = |_: &str, _: &str| None;
    let mut remembered = HashMap::new();

    let answers = resolve_signatures_with(&programs, &mut remembered, &none, &check);
    assert_eq!(answers.len(), 2);
    assert_eq!(answers["a"], vendor());
    assert_eq!(answers["b"], vendor());
    assert_eq!(*asked.lock().unwrap(), vec![exe_text.clone()]);

    resolve_signatures_with(&programs, &mut remembered, &none, &check);
    assert_eq!(asked.lock().unwrap().len(), 1, "remembered");

    std::fs::write(&exe, "version two, a different size").unwrap();
    resolve_signatures_with(&programs, &mut remembered, &none, &check);
    assert_eq!(asked.lock().unwrap().len(), 2, "asked again after the file changed");
}

#[test]
fn a_file_windows_could_not_answer_for_is_asked_again_not_remembered_as_no_answer() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let dir = temp_dir("retry");
    let exe = dir.join("busy.exe");
    std::fs::write(&exe, "x").unwrap();
    let program = Program {
        id: "p".into(),
        name: "P".into(),
        uninstall_string: Some(format!("\"{}\"", exe.display())),
        ..Program::default()
    };
    let calls = AtomicUsize::new(0);
    // The first call fails the way a sharing violation does; the second is answered.
    let check = |_: &str| (calls.fetch_add(1, Ordering::Relaxed) > 0).then(vendor);
    let none = |_: &str, _: &str| None;
    let mut remembered = HashMap::new();
    assert!(resolve_signatures_with(std::slice::from_ref(&program), &mut remembered, &none, &check).is_empty());
    assert!(remembered.is_empty());
    let answers = resolve_signatures_with(std::slice::from_ref(&program), &mut remembered, &none, &check);
    assert_eq!(answers["p"], vendor());
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}

#[test]
fn a_program_whose_file_is_gone_is_left_out() {
    let dir = temp_dir("gone");
    let program = Program {
        id: "x".into(),
        name: "X".into(),
        uninstall_string: Some(format!("\"{}\"", dir.join("gone.exe").display())),
        ..Program::default()
    };
    let check = |_: &str| -> Option<Signature> { panic!("nothing to ask about") };
    let none = |_: &str, _: &str| None;
    assert!(resolve_signatures_with(&[program], &mut HashMap::new(), &none, &check).is_empty());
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
        super::gone::when_over(&dir);
        let plain = dir.join("tool.exe");
        std::fs::write(&plain, b"MZ not really a program").unwrap();
        let answer = check_file(plain.to_str().unwrap());
        assert!(answer.as_ref().is_none_or(|a| a.status == SigStatus::Unsigned), "{answer:?}");
        assert!(check_file(r"C:\no\such.exe").is_none());
    }

    /// PowerShell 5.1 looks in Windows' catalogs first, so a file signed both ways
    /// names the catalog's signer: curl.exe is signed inside itself by "Microsoft 3rd
    /// Party Application Component" and in a catalog by "Microsoft Windows".
    #[test]
    fn a_file_signed_both_ways_names_the_catalogs_signer() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let curl = format!(r"{system}\System32\curl.exe");
        if !std::path::Path::new(&curl).exists() {
            return;
        }
        let answer = check_file(&curl).expect("an answer");
        assert_eq!(answer.status, SigStatus::Valid);
        assert_eq!(answer.signer.as_deref(), Some("Microsoft Windows"));
    }

    /// 3.x names the signer of a broken file too (`SignerCertificate` is set on a HashMismatch).
    #[test]
    fn a_changed_signed_file_is_broken_and_still_names_its_signer() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let dir = std::env::temp_dir().join(format!("prune-sig-broken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        super::gone::when_over(&dir);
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
