//! Versions and the main-executable search, ported from 3.x's
//! versionText.test.js, findMainExecutable.test.js and programVersions.test.js.

#![cfg(windows)]

#[path = "support/gone.rs"]
mod gone;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use prune_core::programs::model::Program;
use prune_core::programs::versions::*;

fn v(raw: &str) -> Option<String> {
    normalize_file_version(raw)
}

#[test]
fn real_versions_pass_through() {
    for ok in ["2.8.0.42", "16.17.810.4348", "138.0.0", "2026.08.19.11.06", "1.19.0-6+20260826.181057"] {
        assert_eq!(v(ok).as_deref(), Some(ok));
    }
}

#[test]
fn punctuation_is_repaired_and_never_the_numbers() {
    assert_eq!(v("0, 734, 0, 7340917").as_deref(), Some("0.734.0.7340917"));
    assert_eq!(v("1,2,3,4").as_deref(), Some("1.2.3.4"));
    assert_eq!(v("  3.4.1  ").as_deref(), Some("3.4.1"));
    assert_eq!(v("v3.4.1").as_deref(), Some("3.4.1"));
    assert_eq!(v("Version 3.4.1").as_deref(), Some("3.4.1"));
}

#[test]
fn what_is_not_a_version_is_a_blank() {
    // The linker's default, a commit hash, prose, and a lone dash.
    for bad in [
        "",
        "   ",
        "1.0.0.0",
        "0.0.0.0",
        "1, 0, 0, 0",
        "6a95c09f1c731857808b405d",
        "deadbeefcafe1234",
        "Copyright Contoso",
        "-",
    ] {
        assert_eq!(v(bad), None, "{bad:?}");
    }
    assert_eq!(v("4.1.2 (build 9931, compiled 2026-01-04 by the release runner)"), None);
}

// ---- parity pins against versionText.js (each is a place the port could drift)

#[test]
fn whitespace_is_javascripts_not_rusts() {
    // JS trim() and \s include U+FEFF and exclude U+0085.
    assert_eq!(v("\u{feff}3.4.1\u{feff}").as_deref(), Some("3.4.1"));
    assert_eq!(v("\u{a0}3.4.1\u{3000}").as_deref(), Some("3.4.1"));
    assert_eq!(v("1,\u{feff}2,\u{feff}3").as_deref(), Some("1.2.3"));
    assert_eq!(v("\u{85}3.4.1"), None);
    assert_eq!(v("Version\u{feff}3.4.1").as_deref(), Some("3.4.1"));
}

#[test]
fn version_prefix_is_ascii_and_case_blind_and_never_panics() {
    assert_eq!(v("VERSION 3.4.1").as_deref(), Some("3.4.1"));
    assert_eq!(v("V3.4.1").as_deref(), Some("3.4.1"));
    // "version" needs whitespace after it, and "v" needs a digit after it.
    assert_eq!(v("version3.4.1"), None);
    assert_eq!(v("v.3"), None);
    // Multi-byte text right where the prefix is sliced must not panic.
    assert_eq!(v("versi\u{130}on 3.4.1"), None);
    assert_eq!(v("\u{212a}ersion 3"), None);
    // The prefix is removed once, in JS's order: "v" first, then "version".
    assert_eq!(v("vVersion 3"), None);
    assert_eq!(v("Version v3.4.1"), None);
}

#[test]
fn length_is_counted_in_utf16_units_like_javascript() {
    let thirty_two = format!("1.{}", "2".repeat(30));
    assert_eq!(v(&thirty_two).as_deref(), Some(thirty_two.as_str()));
    assert_eq!(v(&format!("{thirty_two}2")), None);
    // 15 astral characters are 30 UTF-16 units (kept), 17 are 34 (dropped), though both are under 32 chars.
    let astral = "\u{1d7ce}";
    assert_eq!(v(&format!("1.{}", astral.repeat(14))).as_deref(), Some(format!("1.{}", astral.repeat(14)).as_str()));
    assert_eq!(v(&format!("1.{}", astral.repeat(16))), None);
}

#[test]
fn a_hash_is_twelve_or_more_hex_digits_and_a_dotless_number_is_not() {
    assert_eq!(v("123456789012"), None); // twelve hex digits: a hash, even though it is all digits
    assert_eq!(v("12345678901").as_deref(), Some("12345678901"));
    assert_eq!(v("2026").as_deref(), Some("2026"));
    assert_eq!(v("1.0.0").as_deref(), None);
    assert_eq!(v("0"), None);
    assert_eq!(v("1.0"), Some("1.0".into()));
    assert_eq!(v("1,0,0"), None);
}

#[test]
fn a_version_must_start_with_a_digit() {
    assert_eq!(v("build 12"), None);
    assert_eq!(v("r2"), None);
    assert_eq!(v("2r").as_deref(), Some("2r"));
    // Only ASCII digits count, as in JS's \d.
    assert_eq!(v("\u{663}.1"), None);
    // Commas are only repaired when every part is digits.
    assert_eq!(v("1, 2, x").as_deref(), Some("1, 2, x")); // not repaired, but short and digit-first
    assert_eq!(v("1,,2").as_deref(), Some("1,,2"));
}

fn scratch() -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir =
        std::env::temp_dir().join(format!("prune-exe-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    dir
}

fn exe(path: PathBuf, bytes: usize) -> String {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, vec![0u8; bytes]).unwrap();
    path.to_string_lossy().replace('/', "\\")
}

#[test]
fn the_executable_named_after_the_program_wins_at_any_depth() {
    let dir = scratch();
    exe(dir.join("other.exe"), 5000);
    let wanted = exe(dir.join("Launcher/Portal/Binaries/Win64/EpicGamesLauncher.exe"), 10);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Epic Games Launcher"), Some(wanted));
    let versioned = scratch();
    let discord = exe(versioned.join("app-1.0.9255/Discord.exe"), 10);
    assert_eq!(find_main_executable(versioned.to_str().unwrap(), "Discord"), Some(discord));
    let punctuated = scratch();
    let cpuz = exe(punctuated.join("CPU-Z 2.20.exe"), 10);
    assert_eq!(find_main_executable(punctuated.to_str().unwrap(), "cpu z 2.20"), Some(cpuz));
}

#[test]
fn without_a_name_match_the_largest_real_executable_wins_never_a_stub() {
    let dir = scratch();
    exe(dir.join("unins000.exe"), 9000);
    exe(dir.join("Update.exe"), 9000);
    exe(dir.join("setup.exe"), 9000);
    exe(dir.join("small.exe"), 10);
    let big = exe(dir.join("sub/real.exe"), 500);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Unrelated"), Some(big));
    // ...but an uninstaller-looking name IS the answer when it is the program's name.
    let wanted = exe(dir.join("Update.exe"), 9000);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Update"), Some(wanted));
}

#[test]
fn nothing_to_find_is_none() {
    let dir = scratch();
    fs::write(dir.join("readme.txt"), "x").unwrap();
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Thing"), None);
    assert_eq!(find_main_executable(r"C:\no\such\folder", "Thing"), None);
    assert_eq!(find_main_executable("", "Thing"), None);
    assert_eq!(find_main_executable("   ", "Thing"), None);
}

#[test]
fn it_gives_up_on_an_unbounded_tree() {
    let dir = scratch();
    for i in 0..300 {
        fs::create_dir_all(dir.join(format!("d{i}/inner"))).unwrap();
    }
    let started = std::time::Instant::now();
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "x"), None);
    assert!(started.elapsed().as_secs() < 2);
}

// ---- parity pins against findMainExecutable.js

#[test]
fn it_looks_four_folders_down_and_no_further() {
    let dir = scratch();
    let four = exe(dir.join("a/b/c/d/App.exe"), 10);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "App"), Some(four));
    let past = scratch();
    exe(past.join("a/b/c/d/e/App.exe"), 10);
    assert_eq!(find_main_executable(past.to_str().unwrap(), "App"), None);
}

#[test]
fn it_opens_at_most_120_folders_in_breadth_first_order() {
    // The root plus 119 more are opened; the executable sits in the 121st.
    let dir = scratch();
    for i in 0..150 {
        fs::create_dir_all(dir.join(format!("d{i:03}"))).unwrap();
    }
    exe(dir.join("d118/App.exe"), 10); // the 119th subfolder: root + d000..d118 = 120 opened
    let reached = find_main_executable(dir.to_str().unwrap(), "App");
    assert!(reached.is_some());
    let late = scratch();
    for i in 0..150 {
        fs::create_dir_all(late.join(format!("d{i:03}"))).unwrap();
    }
    exe(late.join("d119/App.exe"), 10);
    assert_eq!(find_main_executable(late.to_str().unwrap(), "App"), None);
}

#[test]
fn the_first_largest_wins_a_tie_and_a_shallower_name_match_wins_at_once() {
    let dir = scratch();
    let first = exe(dir.join("aaa.exe"), 100);
    exe(dir.join("bbb.exe"), 100);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Unrelated"), Some(first));
    // A name match in the very first folder beats a bigger file listed before it.
    exe(dir.join("aaa-big.exe"), 9000);
    let named = exe(dir.join("zzz.exe"), 1);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "zzz"), Some(named));
}

#[test]
fn stub_prefixes_are_skipped_in_any_case_and_exe_is_case_blind() {
    let dir = scratch();
    for stub in [
        "UNINS000.EXE",
        "Setup64.exe",
        "CrashReporter.exe",
        "node.exe",
        "7zFM.exe",
        "Helper.exe",
        "VC_Redist.x64.exe",
        "dotnet.exe",
    ] {
        exe(dir.join(stub), 9000);
    }
    let real = exe(dir.join("Game.EXE"), 10);
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Unrelated"), Some(real));
    // A stub name appearing later in the file name is not a stub ("MyUpdate.exe").
    let mid = scratch();
    let mine = exe(mid.join("MyUpdate.exe"), 10);
    assert_eq!(find_main_executable(mid.to_str().unwrap(), "Unrelated"), Some(mine));
}

#[test]
fn a_trailing_or_forward_separator_and_dot_segments_come_out_as_node_would_join_them() {
    let dir = scratch();
    let base = dir.to_str().unwrap().to_owned();
    let wanted = exe(dir.join("sub/App.exe"), 10);
    assert_eq!(find_main_executable(&format!("{base}\\\\"), "App"), Some(wanted.clone()));
    assert_eq!(find_main_executable(&format!("{}/", base.replace('\\', "/")), "App"), Some(wanted.clone()));
    assert_eq!(find_main_executable(&format!("{base}\\sub\\..\\.\\sub"), "App"), Some(wanted));
}

#[test]
fn a_linked_folder_or_executable_is_never_followed_or_picked() {
    let dir = scratch();
    let outside = scratch();
    exe(outside.join("Linked.exe"), 9000);
    // A junction needs no privilege; a failure to make one means this machine cannot test it.
    let made = std::process::Command::new(prune_core::system::system_program("cmd.exe").expect("System32"))
        .args(["/c", "mklink", "/J"])
        .arg(dir.join("link"))
        .arg(&outside)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let real = exe(dir.join("Real.exe"), 10);
    // With or without the junction, the answer is the real file and never one reached through the link.
    let _ = made;
    assert_eq!(find_main_executable(dir.to_str().unwrap(), "Linked"), Some(real));
}

#[test]
fn a_real_binarys_version_resource_is_read() {
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let (file, product) =
        read_version_strings(&format!(r"{system}\System32\notepad.exe")).expect("notepad has a version resource");
    assert!(
        normalize_file_version(&file).is_some() || normalize_file_version(&product).is_some(),
        "{file} / {product}"
    );
    assert!(read_version_strings(r"C:\no\such.exe").is_none());
}

#[test]
fn an_uninstaller_never_supplies_a_programs_version() {
    let p = Program {
        id: "x".into(),
        name: "Canon".into(),
        display_icon: Some(r"C:\CanonIJ Uninstaller Information\DELDRV64.exe".into()),
        ..Program::default()
    };
    assert_eq!(version_source_for(&p, None), None);
    let own = Program { display_icon: Some(r"C:\Riot\RiotClient.exe,0".into()), ..p };
    assert_eq!(version_source_for(&own, None).as_deref(), Some(r"C:\Riot\RiotClient.exe"));
}

// ---- parity pins against programVersions.js

fn with_icon(icon: &str) -> Program {
    Program { id: "x".into(), name: "Nothing Matches".into(), display_icon: Some(icon.into()), ..Program::default() }
}

#[test]
fn only_exe_and_dll_files_carry_a_version_and_installer_names_are_caught_anywhere() {
    // An .ico has no version resource in it.
    assert_eq!(version_source_for(&with_icon(r"C:\App\app.ico"), None), None);
    assert_eq!(version_source_for(&with_icon(r"C:\App\app.DLL,3"), None).as_deref(), Some(r"C:\App\app.DLL"));
    // "inst", "setup" and "deldrv" anywhere in the path, in any case.
    for bad in [
        r"C:\x\sdbinst.exe",
        r"C:\x\oalinst.exe",
        r"C:\x\Setup.exe",
        r"C:\Instagram\app.exe",
        r"C:\Setup Files\app.exe",
        r"C:\x\DELDRV64.exe",
    ] {
        assert_eq!(version_source_for(&with_icon(bad), None), None, "{bad}");
    }
    // 3.x's pattern is "inst", not "unins": Inno's unins000.exe passes it, exactly as in 3.x.
    assert_eq!(version_source_for(&with_icon(r"C:\x\unins000.exe"), None).as_deref(), Some(r"C:\x\unins000.exe"));
    // A quoted DisplayIcon is unquoted.
    assert_eq!(version_source_for(&with_icon(r#""C:\App\Real.exe",0"#), None).as_deref(), Some(r"C:\App\Real.exe"));
}

#[test]
fn an_unusable_declared_icon_falls_through_to_the_install_folder() {
    let dir = scratch();
    let real = exe(dir.join("Nothing Matches.exe"), 10);
    let p = with_icon(r"C:\App\uninstall.exe");
    assert_eq!(version_source_for(&p, Some(dir.to_str().unwrap())).as_deref(), Some(real.as_str()));
    // ...but a folder whose only executable is an installer gives nothing.
    let only_installer = scratch();
    exe(only_installer.join("Nothing Matches Setup.exe"), 10);
    assert_eq!(version_source_for(&p, Some(only_installer.to_str().unwrap())), None);
    assert_eq!(version_source_for(&p, Some("")), None);
}

#[test]
fn a_program_with_a_version_is_left_alone_and_one_with_nowhere_to_look_stays_blank() {
    let have = Program {
        id: "a".into(),
        name: "A".into(),
        version: "1.2".into(),
        display_icon: Some(r"C:\Windows\System32\notepad.exe".into()),
        ..Program::default()
    };
    let none = Program { id: "b".into(), name: "B".into(), ..Program::default() };
    let got = resolve_versions(&[have, none]);
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn a_binarys_own_version_is_resolved_and_an_empty_install_location_falls_through() {
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let notepad = Program {
        id: "n".into(),
        name: "Nothing".into(),
        display_icon: Some(format!(r"{system}\System32\notepad.exe,0")),
        ..Program::default()
    };
    // JS `installLocation || steamPath`: "" counts as absent, so the DisplayIcon rung still answers.
    let blank_location = Program { id: "m".into(), install_location: Some(String::new()), ..notepad.clone() };
    let got = resolve_versions(&[notepad, blank_location]);
    assert!(got.get("n").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit())), "{got:?}");
    assert_eq!(got.get("n"), got.get("m"));
}

/// Against 3.x's own answer for this PC: `PRUNE_3X_DIR` names the folder holding
/// a saved `/api/programs/versions` response as `versions.json`.
#[test]
fn matches_3x_versions_for_this_pc() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR") else { return };
    let theirs: serde_json::Value =
        serde_json::from_slice(&fs::read(PathBuf::from(dir).join("versions.json")).unwrap()).unwrap();
    let theirs: std::collections::BTreeMap<String, String> = theirs["versions"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect();
    let programs = prune_core::programs::registry::list_installed_programs();
    let ours: std::collections::BTreeMap<String, String> = resolve_versions(&programs).into_iter().collect();
    assert_eq!(ours, theirs);
}

#[test]
fn a_language_table_without_a_file_version_reads_as_nothing_like_dotnet() {
    let s = |t: &str| Some(t.to_owned());
    assert_eq!(accept_table(s("1.2.3.4"), s("1.2")), Some(("1.2.3.4".into(), "1.2".into())));
    assert_eq!(accept_table(s("1.2.3.4"), None), Some(("1.2.3.4".into(), String::new())));
    // ProductVersion alone is not enough, and neither is an empty FileVersion.
    assert_eq!(accept_table(None, s("gcomp_rel 36602504")), None);
    assert_eq!(accept_table(s(""), s("git-2026-08-28-1c304f2a22")), None);
}
