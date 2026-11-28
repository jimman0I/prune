//! Icon sources and extraction, ported from 3.x's iconSource.test.js,
//! genericIcon.test.js, msiProductIcon.test.js, iconTypeFallback.js and
//! programIcons.test.js. Task 13 (Store and extension icons) adds its tests
//! to this file: the pure ones at the top level, the Windows ones and the live
//! 3.x comparison in `windows_only`.

use prune_core::programs::icons::*;
use prune_core::programs::model::Program;
use prune_core::programs::paths::IconSource;
use serde_json::json;
use std::collections::HashMap;

#[test]
fn only_types_whose_icon_is_not_inside_the_file_get_a_type_icon() {
    for own in ["C:\\a\\setup.exe", "x.DLL", "y.msi", "z.ico", "p.MSP", "q.mun"] {
        assert_eq!(type_icon_extension(own), None, "{own}");
    }
    assert_eq!(type_icon_extension(r"C:\Users\u\run.CMD").as_deref(), Some(".cmd"));
    assert_eq!(type_icon_extension(r"C:\Windows\System32\drivers\etc\hosts"), None);
    assert_eq!(type_icon_extension(r"C:\dir.with.dots\noext"), None);
}

#[test]
fn a_shortcut_is_not_on_3xs_own_icon_list() {
    // 3.x's OWN_ICON_TYPES has no .lnk, so a shortcut whose icon cannot be read
    // still gets the shell's shortcut glyph.
    assert_eq!(type_icon_extension(r"C:\Users\u\Desktop\App.LNK").as_deref(), Some(".lnk"));
    // Twelve characters after the dot at most, as in 3.x's regex.
    assert_eq!(type_icon_extension("a.abcdefghijkl").as_deref(), Some(".abcdefghijkl"));
    assert_eq!(type_icon_extension("a.abcdefghijklm"), None);
    assert_eq!(type_icon_extension("a."), None);
    assert_eq!(type_icon_extension(""), None);
}

#[test]
fn a_bootstrapper_is_a_whole_path_segment_of_the_package_cache() {
    assert!(is_bootstrapper_path(r"C:\ProgramData\Package Cache\{a}\vc_redist.x64.exe"));
    assert!(is_bootstrapper_path("c:/programdata/package cache/{a}/x.exe"));
    assert!(!is_bootstrapper_path(r"C:\Program Files\Package Cache Tools\x.exe"));
    assert!(!is_bootstrapper_path(r"C:\Program Files\Acme\x.exe"));
    assert!(!is_bootstrapper_path(""));
}

#[test]
fn a_product_family_ignores_versions_and_architectures_but_not_dotted_products() {
    assert_eq!(product_family("Python 3.14.5 (64-bit)"), product_family("Python 3.12.3 (64-bit)"));
    assert_eq!(
        product_family("Microsoft Visual C++ 2015-2022 Redistributable (x64) - 14.38.33135"),
        product_family("Microsoft Visual C++ 2015-2022 Redistributable (x86) - 14.38.33135")
    );
    assert_ne!(
        product_family("Microsoft Visual C++ Redistributable"),
        product_family("Microsoft Windows Desktop Runtime")
    );
    // ".NET" is dotted and is a product: collapsing these would hide the very check.
    assert_ne!(product_family(".NET SDK 8.0"), product_family("ASP.NET Core 8.0"));
    assert_eq!(product_family("7-Zip 22.01"), "7-zip");
    assert_eq!(product_family("1.2.3"), "1.2.3");
    assert_eq!(product_family(""), "");
}

#[test]
fn a_product_family_splits_where_3xs_regexes_split() {
    // `split(/\s+-\s+/)[0]`: any run of whitespace either side of the hyphen,
    // and a hyphen without whitespace on both sides is not a suffix.
    assert_eq!(product_family("Foo Bar   -\t2.0"), "foo bar");
    assert_eq!(product_family("Foo-Bar 2.0"), "foo-bar");
    assert_eq!(product_family("Foo Bar -2.0"), "foo bar -2.0");
    // `replace(/\([^)]*\)/g, ' ')`: up to the first ")", no nesting, and an
    // unclosed "(" stays.
    assert_eq!(product_family("Acme (x64 (beta) Tools"), "acme tools");
    assert_eq!(product_family("Acme (beta) Pro (x86)"), "acme pro");
    assert_eq!(product_family("Acme (never closed Tools"), "acme (never closed tools");
    // A name that is only a version keeps itself, as a name.
    assert_eq!(product_family("v2.0 (64-bit)"), "v2.0 (64-bit)");
    // A version welded to an architecture splits; one welded to anything else does not.
    assert_eq!(product_family("Tool 7.6.5.0-x64"), "tool");
    assert_eq!(product_family("Tool 7.6.5.0-final"), "tool 7.6.5.0-final");
}

fn entry<'a>(id: &'a str, name: &'a str, path: &'a str, picture: u64) -> IconEntry<'a> {
    IconEntry { id, name, path, picture }
}

#[test]
fn an_installers_default_glyph_is_thrown_away_only_when_both_signals_fire() {
    let cache = r"C:\ProgramData\Package Cache\{a}\x.exe";
    // Nineteen different products sharing the WiX setup glyph from the Package Cache.
    let all = [
        entry("vc", "Microsoft Visual C++ Redistributable", cache, 1),
        entry("rt", "Microsoft Windows Desktop Runtime", cache, 1),
        entry("sdk", ".NET SDK 8.0", cache, 1),
    ];
    let rejected = generic_icon_ids(&all);
    assert_eq!(rejected.len(), 3);

    // Two architectures of ONE product sharing a picture: that is its real icon.
    let same = [entry("a", "Python 3.14 (64-bit)", cache, 2), entry("b", "Python 3.12 (64-bit)", cache, 2)];
    assert!(generic_icon_ids(&same).is_empty());

    // Vendor branding from the product's OWN folder is never touched, even across products.
    let own = r"C:\Program Files\NVIDIA\x.exe";
    let branded = [
        entry("g", "NVIDIA GeForce", own, 3),
        entry("p", "NVIDIA PhysX", own, 3),
        entry("c", "NVIDIA Container", cache, 3),
    ];
    assert!(generic_icon_ids(&branded).is_empty());
    assert!(generic_icon_ids(&[entry("only", "One", cache, 4)]).is_empty());
}

#[test]
fn each_picture_is_judged_on_its_own() {
    let cache = r"C:\ProgramData\Package Cache\{a}\x.exe";
    let entries = [
        entry("a", "Alpha Tools", cache, 1),
        entry("b", "Beta Suite", cache, 1),
        entry("c", "Gamma 1.0", cache, 2),
        entry("d", "Gamma 2.0", cache, 2),
    ];
    let rejected = generic_icon_ids(&entries);
    assert_eq!(rejected, ["a", "b"].iter().map(|s| (*s).to_owned()).collect());
    assert!(generic_icon_ids(&[]).is_empty());
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_declared_store_logo_is_a_stem_to_match_not_a_path_to_open() {
    let files = names(&[
        "PaintAppList.scale-200.png",
        "PaintAppList.targetsize-48.png",
        "PaintAppList.targetsize-32_altform-unplated.png",
        "PaintAppList.targetsize-32.png",
        "Other.png",
    ]);
    assert_eq!(
        pick_logo_file(r"Assets\PaintAppList.png", &files).as_deref(),
        Some("PaintAppList.targetsize-32_altform-unplated.png")
    );
    // The exact file wins when it is really there.
    assert_eq!(pick_logo_file("Other.png", &files).as_deref(), Some("Other.png"));
    assert_eq!(pick_logo_file("Missing.png", &files), None);
    assert_eq!(pick_logo_file("", &files), None);
    assert_eq!(pick_logo_file("X.png", &[]), None);
}

#[test]
fn a_store_logo_falls_back_and_never_matches_a_longer_name() {
    // 3.x's packageIcons.test.js.
    assert_eq!(pick_logo_file(r"Assets\App.png", &names(&["App.scale-400.png"])).as_deref(), Some("App.scale-400.png"));
    assert_eq!(pick_logo_file(r"Assets\App.png", &names(&["AppList.targetsize-32.png"])), None);
    assert_eq!(
        pick_logo_file(
            r"Assets\Square44x44Logo.png",
            &names(&["Square44x44Logo.png", "Square44x44Logo.scale-200.png"])
        )
        .as_deref(),
        Some("Square44x44Logo.png")
    );
    // A declared name with no extension is its own stem (node's extname("App") is "").
    assert_eq!(
        pick_logo_file("Assets/App", &names(&["App.targetsize-24.png"])).as_deref(),
        Some("App.targetsize-24.png")
    );
}

#[test]
fn an_extension_icon_is_the_size_closest_to_48_and_on_a_tie_the_larger() {
    assert_eq!(pick_extension_icon(&json!({"16":"a.png","48":"b.png","128":"c.png"})).as_deref(), Some("b.png"));
    assert_eq!(pick_extension_icon(&json!({"32":"a.png","64":"b.png"})).as_deref(), Some("b.png"));
    assert_eq!(pick_extension_icon(&json!({"128":"only.png"})).as_deref(), Some("only.png"));
    assert_eq!(pick_extension_icon(&json!({"notasize":"x.png","48":"good.png"})).as_deref(), Some("good.png"));
    assert_eq!(pick_extension_icon(&json!({"x":"a.png","16":""})), None);
    assert_eq!(pick_extension_icon(&json!({"48":""})), None);
    assert_eq!(pick_extension_icon(&json!({})), None);
    assert_eq!(pick_extension_icon(&json!(null)), None);
}

#[test]
fn a_product_icon_is_parsed_in_3xs_order_quotes_first_then_the_index() {
    let source = |raw| parse_product_icon(raw).map(|s| (s.path, s.index));
    // Quote outside the index: 3.x leaves a stray quote on the path (and so drops the icon).
    assert_eq!(source(r#""C:\x.ico",0"#), Some((r#"C:\x.ico""#.to_owned(), 0)));
    // Quote around path and index: both belong inside the quotes.
    assert_eq!(source(r#""C:\x.ico,3""#), Some((r"C:\x.ico".to_owned(), 3)));
    // Bare path, with and without an index, and a comma that is part of the path.
    assert_eq!(source(r"  C:\Installer\x.ico , -2 "), Some((r"C:\Installer\x.ico".to_owned(), -2)));
    assert_eq!(source(r"C:\Installer\x.ico"), Some((r"C:\Installer\x.ico".to_owned(), 0)));
    assert_eq!(source(r"C:\Foo, Inc\x.ico"), Some((r"C:\Foo, Inc\x.ico".to_owned(), 0)));
    assert_eq!(source(""), None);
    assert_eq!(source(r#""""#), None);
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("prune-icons-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_ladder_is_display_icon_then_the_binary_then_the_uninstaller_then_windows_installer() {
    let dir = scratch("ladder");
    let install = dir.join("Acme");
    std::fs::create_dir_all(&install).unwrap();
    std::fs::write(install.join("acme.exe"), b"MZ").unwrap();

    let msi_code = "{12345678-1234-1234-1234-123456789ABC}";
    let msi: HashMap<String, IconSource> =
        HashMap::from([(msi_code.to_owned(), IconSource { path: r"C:\Windows\Installer\x.ico".into(), index: 2 })]);
    let program = |display_icon: Option<&str>, location: Option<&str>, uninstall: Option<&str>| Program {
        name: "Acme".into(),
        display_icon: display_icon.map(str::to_owned),
        install_location: location.map(str::to_owned),
        uninstall_string: uninstall.map(str::to_owned),
        ..Program::default()
    };
    let location = install.to_string_lossy().into_owned();
    let uninstaller = r"C:\Elsewhere\unins000.exe";
    let msiexec = format!("MsiExec.exe /X{msi_code}");

    // 1. DisplayIcon beats everything, even when the file is not there.
    let first =
        icon_source_ladder(&program(Some(r"C:\Gone\app.ico,3"), Some(&location), Some(uninstaller)), &msi).unwrap();
    assert_eq!((first.path.as_str(), first.index), (r"C:\Gone\app.ico", 3));

    // 2. No DisplayIcon: the real binary in InstallLocation beats the uninstaller
    //    (Squirrel's Update.exe carries no icon: that ordering once cost Discord its own).
    let second = icon_source_ladder(&program(None, Some(&location), Some(uninstaller)), &msi).unwrap();
    assert!(second.path.to_lowercase().ends_with("acme.exe"), "{}", second.path);
    assert_eq!(second.index, 0);

    // 3. Nothing found in the folder: the uninstaller.
    let empty = dir.join("Empty");
    std::fs::create_dir_all(&empty).unwrap();
    let third = icon_source_ladder(&program(None, Some(&empty.to_string_lossy()), Some(uninstaller)), &msi).unwrap();
    assert_eq!(third.path, uninstaller);

    // 4. An msiexec uninstaller is refused as a source, so Windows Installer's ProductIcon is next.
    let fourth = icon_source_ladder(&program(None, None, Some(&msiexec)), &msi).unwrap();
    assert_eq!((fourth.path.as_str(), fourth.index), (r"C:\Windows\Installer\x.ico", 2));

    // Nothing at all, and an MSI product Windows Installer has no icon for.
    assert_eq!(icon_source_ladder(&program(None, None, None), &msi), None);
    assert_eq!(icon_source_ladder(&program(None, None, Some(&msiexec)), &HashMap::new()), None);

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
mod windows_only {
    use super::*;

    #[test]
    fn a_real_executables_icon_is_extracted_at_64_pixels_with_transparency() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let image = extract_icon(&format!(r"{system}\System32\notepad.exe"), 0).expect("notepad has an icon");
        assert_eq!((image.width, image.height), (64, 64));
        assert_eq!(image.rgba.len(), 64 * 64 * 4);
        let pixels: std::collections::HashSet<&[u8]> = image.rgba.chunks_exact(4).collect();
        assert!(pixels.len() > 8, "an icon is a picture, not one colour");
        assert!(image.rgba.chunks_exact(4).any(|p| p[3] > 0), "and it is visible");
        assert!(extract_icon(r"C:\no\such.exe", 0).is_none());
    }

    #[test]
    fn an_icon_index_picks_a_different_picture() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let dll = format!(r"{system}\System32\imageres.dll");
        let (a, b) = (extract_icon(&dll, 0).expect("icon 0"), extract_icon(&dll, 3).expect("icon 3"));
        assert_ne!(a, b);
    }

    #[test]
    fn the_shells_script_icon_is_found_by_name_alone() {
        assert!(file_type_icon(".cmd").is_some());
        assert!(file_type_icon(".CMD").is_some());
    }

    #[test]
    fn the_shell_is_asked_for_a_type_icon_by_many_threads_at_once() {
        // Unserialized, `SHGetFileInfoW` succeeds and returns a null icon for all but one caller.
        let threads: Vec<_> = (0..8).map(|_| std::thread::spawn(|| file_type_icon(".cmd").is_some())).collect();
        for thread in threads {
            assert!(thread.join().unwrap());
        }
    }

    #[test]
    fn only_a_real_extension_is_asked_of_the_shell() {
        // 3.x's getFileTypeIcons: a letter is required (a version folder is not a type) and the shape is fixed.
        for bad in ["", ".", ".9255", "cmd", ".a b", ".abcdefghijklm", ".a.b"] {
            assert!(file_type_icon(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn a_missing_file_gets_an_icon_from_its_type_only_where_the_type_says_something() {
        let program = |id: &str, icon: &str| Program {
            id: id.into(),
            name: id.into(),
            display_icon: Some(icon.into()),
            ..Program::default()
        };
        let programs = [
            program("script", r"C:\prune-no-such-dir\run.cmd"),
            program("exe", r"C:\prune-no-such-dir\run.exe"),
            program("installer", r"C:\prune-no-such-dir\run.msi"),
            program("bare", r"C:\prune-no-such-dir\hosts"),
        ];
        let icons = resolve_program_icons(&programs);
        assert!(icons.contains_key("script"));
        for none in ["exe", "installer", "bare"] {
            assert!(!icons.contains_key(none), "{none}");
        }
    }

    #[test]
    fn programs_pointing_at_one_file_share_one_picture() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let notepad = format!(r"{system}\System32\notepad.exe");
        let program = |id: &str| Program {
            id: id.into(),
            name: id.into(),
            display_icon: Some(notepad.clone()),
            ..Program::default()
        };
        let icons = resolve_program_icons(&[program("one"), program("two")]);
        assert_eq!(icons.len(), 2);
        assert_eq!(icons["one"], icons["two"]);
        assert!(resolve_program_icons(&[]).is_empty());
    }

    /// Against 3.x's answer for this PC (`icons.json` in `PRUNE_3X_DIR`): the same
    /// programs get an icon. The pictures themselves are not compared, 3.x went
    /// through GDI+ and PowerShell where this goes through GDI directly. Task 13
    /// adds the Store and extension icons beside this check.
    #[test]
    #[ignore = "needs PRUNE_3X_DIR"]
    fn matches_3x_coverage_on_this_machine() {
        let dir = std::path::PathBuf::from(std::env::var_os("PRUNE_3X_DIR").expect("set PRUNE_3X_DIR"));
        let theirs: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("icons.json")).unwrap()).unwrap();
        let theirs = theirs["icons"].as_object().unwrap();

        // Only the programs 3.x listed: anything installed since its snapshot has no 3.x answer.
        let listed: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("programs.json")).unwrap()).unwrap();
        let listed: std::collections::HashSet<&str> =
            listed["programs"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
        let programs: Vec<Program> = prune_core::programs::registry::list_installed_programs()
            .into_iter()
            .filter(|p| listed.contains(p.id.as_str()))
            .collect();
        let started = std::time::Instant::now();
        let ours = resolve_program_icons(&programs);
        eprintln!("3.x had {}, we have {}, in {:?}", theirs.len(), ours.len(), started.elapsed());

        let names: HashMap<&str, &str> = programs.iter().map(|p| (p.id.as_str(), p.name.as_str())).collect();
        let name = |id: &str| names.get(id).copied().unwrap_or("?").to_owned();
        let only_3x: Vec<String> = theirs.keys().filter(|id| !ours.contains_key(*id)).map(|id| name(id)).collect();
        let only_4: Vec<String> = ours.keys().filter(|id| !theirs.contains_key(*id)).map(|id| name(id)).collect();
        eprintln!("3.x only ({}): {only_3x:?}", only_3x.len());
        eprintln!("4.0 only ({}): {only_4:?}", only_4.len());
        assert!(only_3x.is_empty() && only_4.is_empty(), "icon coverage differs from 3.x");
    }
}
