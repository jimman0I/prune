//! Icon sources and extraction, ported from 3.x's iconSource.test.js,
//! genericIcon.test.js, msiProductIcon.test.js, iconTypeFallback.js and
//! programIcons.test.js. Task 13 (Store and extension icons) adds its tests
//! to this file: the pure ones at the top level, the Windows ones and the live
//! 3.x comparison in `windows_only`.

use prune_core::programs::icons::*;
use prune_core::programs::model::Program;
use prune_core::programs::model::Source;
use prune_core::programs::package_icons::*;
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

/// A solid-colour PNG of the given size, written with the `png` crate.
fn write_png(path: &std::path::Path, width: u32, height: u32) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let pixels: Vec<u8> = (0..width * height).flat_map(|_| [200u8, 40, 40, 255]).collect();
    writer.write_image_data(&pixels).unwrap();
}

#[test]
fn a_manifests_logo_is_read_the_way_3xs_two_regexes_read_it() {
    let logo = |xml: &str| declared_store_logo(xml);
    assert_eq!(logo(r#"<uap:VisualElements Square44x44Logo="Assets\A.png" x="1"/>"#).as_deref(), Some(r"Assets\A.png"));
    assert_eq!(logo(r#"<V square44x44logo = "a.png"/>"#).as_deref(), Some("a.png"));
    // Only a double quote opens a value, as in 3.x.
    assert_eq!(logo("<V Square44x44Logo='a.png'/>"), None);
    // An occurrence that does not fit is skipped for the next one, not the end of the search.
    assert_eq!(
        logo(r#"<!-- Square44x44Logo is the list icon --><V Square44x44Logo="b.png"/>"#).as_deref(),
        Some("b.png")
    );
    // An empty value does not fit `[^"]+` either; the element form is the fallback.
    assert_eq!(
        logo(r#"<V Square44x44Logo="" /><P><Logo>Assets/Store.png</Logo></P>"#).as_deref(),
        Some("Assets/Store.png")
    );
    // Its text is not trimmed.
    assert_eq!(logo("<Logo> s.png </Logo>").as_deref(), Some(" s.png "));
    assert_eq!(logo("<Logo></Logo>"), None);
    assert_eq!(logo("<Logo>unclosed"), None);
    assert_eq!(logo("<Logo>a<b</Logo><Logo>c.png</Logo>").as_deref(), Some("c.png"));
    assert_eq!(logo(""), None);
    // Non-ASCII text whose lowercase is a different length must not shift anything.
    assert_eq!(logo("\u{130}\u{130}<V Square44x44Logo=\"z.png\"/>").as_deref(), Some("z.png"));
}

#[test]
fn the_logo_is_read_from_the_manifest() {
    let dir = scratch("logo");
    let assets = dir.join("Assets");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(
        dir.join("AppxManifest.xml"),
        r#"<Package><Applications><Application><uap:VisualElements Square44x44Logo="Assets\PaintAppList.png"/></Application></Applications></Package>"#,
    )
    .unwrap();
    // The declared file is absent: only variants exist, and the unplated one is preferred.
    write_png(&assets.join("PaintAppList.scale-200.png"), 88, 88);
    write_png(&assets.join("PaintAppList.targetsize-32_altform-unplated.png"), 32, 32);
    let icon = store_icon(&dir.to_string_lossy());
    #[cfg(windows)]
    match icon {
        Some(RowIcon::Raster(image)) => assert_eq!((image.width, image.height), (32, 32)),
        other => panic!("expected the 32 px unplated variant, got {other:?}"),
    }
    #[cfg(not(windows))]
    assert!(icon.is_none());
    assert!(store_icon(&dir.join("nowhere").to_string_lossy()).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_svg_is_kept_as_svg_and_an_oversized_or_unknown_file_is_not_an_icon() {
    let dir = scratch("kinds");
    let ext = dir.join("1.0");
    std::fs::create_dir_all(&ext).unwrap();
    std::fs::write(ext.join("manifest.json"), r#"{"icons":{"48":"icon.svg"}}"#).unwrap();
    std::fs::write(ext.join("icon.svg"), b"<svg/>").unwrap();
    assert_eq!(extension_icon(&dir.to_string_lossy()), Some(RowIcon::Svg(b"<svg/>".to_vec())));
    // 3.x refuses a file over 256 KB, an empty one, and a type it has no MIME for.
    std::fs::write(ext.join("icon.svg"), vec![b' '; 256 * 1024 + 1]).unwrap();
    assert_eq!(extension_icon(&dir.to_string_lossy()), None);
    std::fs::write(ext.join("icon.svg"), b"").unwrap();
    assert_eq!(extension_icon(&dir.to_string_lossy()), None);
    std::fs::write(ext.join("manifest.json"), r#"{"icons":{"48":"icon.bmp"}}"#).unwrap();
    std::fs::write(ext.join("icon.bmp"), b"BM").unwrap();
    assert_eq!(extension_icon(&dir.to_string_lossy()), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_extension_falls_back_to_toolbar_icons_only_when_icons_names_nothing_and_skips_a_broken_version() {
    let dir = scratch("toolbar");
    let old = dir.join("1.0");
    let new = dir.join("2.0");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&new).unwrap();
    // The newest-looking folder is tried first; a manifest that is not JSON is skipped.
    std::fs::write(new.join("manifest.json"), "not json").unwrap();
    std::fs::write(
        old.join("manifest.json"),
        r#"{"browser_action":{"default_icon":{"19":"/b.svg"}},"action":{"default_icon":{"19":"a.svg"}}}"#,
    )
    .unwrap();
    std::fs::write(old.join("a.svg"), b"<svg id='a'/>").unwrap();
    std::fs::write(old.join("b.svg"), b"<svg id='b'/>").unwrap();
    // A leading slash is joined under the version folder, and browser_action comes before action.
    assert_eq!(extension_icon(&dir.to_string_lossy()), Some(RowIcon::Svg(b"<svg id='b'/>".to_vec())));
    // `icons` names a file that is not there: 3.x does not move on to the toolbar icons.
    std::fs::write(
        old.join("manifest.json"),
        r#"{"icons":{"16":"missing.svg"},"action":{"default_icon":{"19":"a.svg"}}}"#,
    )
    .unwrap();
    assert_eq!(extension_icon(&dir.to_string_lossy()), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_store_apps_and_extensions_are_looked_up() {
    let dir = scratch("rows");
    let version = dir.join("1.0");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join("manifest.json"), r#"{"icons":{"48":"i.svg"}}"#).unwrap();
    std::fs::write(version.join("i.svg"), b"<svg/>").unwrap();
    let location = dir.to_string_lossy().into_owned();
    let row = |id: &str, source: Source, location: Option<&str>| Program {
        id: id.into(),
        name: id.into(),
        source,
        install_location: location.map(str::to_owned),
        ..Program::default()
    };
    let icons = resolve_package_icons(&[
        row("ext", Source::Extension, Some(&location)),
        row("registry", Source::Registry, Some(&location)),
        row("nowhere", Source::Extension, None),
    ]);
    assert_eq!(icons.keys().collect::<Vec<_>>(), ["ext"]);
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
        let pixels: std::collections::HashSet<&[u8; 4]> = image.rgba.as_chunks::<4>().0.iter().collect();
        assert!(pixels.len() > 8, "an icon is a picture, not one colour");
        assert!(image.rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 0), "and it is visible");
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
    fn a_type_icon_survives_another_thread_ending_com() {
        // Regression: the shell lookup ran in the implicit MTA, so a WIC decode's
        // CoUninitialize on another thread unloaded the shell's COM DLLs from under
        // it (STATUS_ACCESS_VIOLATION, every run of this loop before the fix).
        let dir = scratch("com-race");
        let path = dir.join("a.png");
        write_png(&path, 48, 48);
        std::thread::scope(|scope| {
            scope.spawn(|| (0..200).for_each(|_| assert!(decode_raster(&path).is_some())));
            scope.spawn(|| (0..200).for_each(|_| assert!(file_type_icon(".cmd").is_some())));
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_type_icon_is_the_one_an_initialised_shell_gives() {
        // Without COM the shell cannot reach the associated handler and answers with
        // a generic page, so a PowerShell script looked like a text file. 3.x asked
        // from PowerShell's STA, where they differ.
        assert_ne!(file_type_icon(".ps1"), file_type_icon(".txt"));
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
    #[test]
    fn a_png_is_decoded_and_shrunk_to_fit_64() {
        let dir = scratch("png");
        let big = dir.join("big.png");
        write_png(&big, 256, 128);
        let image = decode_raster(&big).expect("WIC decodes a PNG");
        assert_eq!((image.width, image.height), (64, 32));
        assert_eq!(image.rgba.len(), 64 * 32 * 4);
        assert_eq!(&image.rgba[..4], &[200, 40, 40, 255]);
        // A small image is not enlarged.
        let small = dir.join("small.png");
        write_png(&small, 20, 20);
        let image = decode_raster(&small).unwrap();
        assert_eq!((image.width, image.height), (20, 20));
        assert!(decode_raster(&dir.join("absent.png")).is_none());
        std::fs::write(dir.join("junk.png"), b"not an image").unwrap();
        assert!(decode_raster(&dir.join("junk.png")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_downscale_does_not_darken_the_edge_of_a_transparent_logo() {
        let dir = scratch("fringe");
        let path = dir.join("logo.png");
        // A white square on a fully transparent black background, 128 px.
        let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let mut encoder = png::Encoder::new(file, 128, 128);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let pixels: Vec<u8> = (0..128 * 128)
            .flat_map(|i| {
                let (x, y) = (i % 128, i / 128);
                if (33..96).contains(&x) && (33..96).contains(&y) { [255u8, 255, 255, 255] } else { [0, 0, 0, 0] }
            })
            .collect();
        writer.write_image_data(&pixels).unwrap();
        drop(writer);
        let image = decode_raster(&path).unwrap();
        assert_eq!((image.width, image.height), (64, 64));
        let visible: Vec<&[u8; 4]> = image.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).collect();
        // The odd offset leaves partly covered edge pixels, which is what the check is about.
        assert!(visible.iter().any(|p| p[3] < 255), "no partial-alpha edge to check");
        for p in visible {
            assert!(p[0] >= 250 && p[1] >= 250 && p[2] >= 250, "a dark fringe: {p:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_palette_png_decodes_and_is_shrunk() {
        let dir = scratch("palette");
        let path = dir.join("indexed.png");
        let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let mut encoder = png::Encoder::new(file, 128, 128);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_palette(vec![255, 0, 0, 0, 0, 255]);
        let mut writer = encoder.write_header().unwrap();
        // Left half index 0 (red), right half index 1 (blue).
        let data: Vec<u8> = (0..128 * 128).map(|i| u8::from(i % 128 >= 64)).collect();
        writer.write_image_data(&data).unwrap();
        drop(writer);
        let image = decode_raster(&path).expect("an indexed PNG decodes");
        assert_eq!((image.width, image.height), (64, 64));
        assert_eq!(&image.rgba[..4], &[255, 0, 0, 255]);
        let right = (63 * 4) as usize;
        assert_eq!(&image.rgba[right..right + 4], &[0, 0, 255, 255]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn decoding_is_safe_from_many_threads() {
        let dir = scratch("threads");
        let path = dir.join("a.png");
        write_png(&path, 48, 48);
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let path = path.clone();
                std::thread::spawn(move || decode_raster(&path).is_some())
            })
            .collect();
        for thread in threads {
            assert!(thread.join().unwrap());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Against 3.x's answer for this PC (`package-icons.json`): the same Store
    /// apps and extensions get an icon.
    #[test]
    #[ignore = "needs PRUNE_3X_DIR"]
    fn matches_3x_package_icon_coverage_on_this_machine() {
        let dir = std::path::PathBuf::from(std::env::var_os("PRUNE_3X_DIR").expect("set PRUNE_3X_DIR"));
        let theirs: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("package-icons.json")).unwrap()).unwrap();
        let theirs = theirs["icons"].as_object().unwrap();
        let mut rows = prune_core::programs::store::list_store_apps();
        rows.extend(prune_core::programs::extensions::list_browser_extensions());
        let started = std::time::Instant::now();
        let ours = resolve_package_icons(&rows);
        eprintln!("package icons: {} in {:?}", ours.len(), started.elapsed());
        let seen: std::collections::HashSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        // Only ids 3.x captured AND this PC still has: a package that auto-updated since the
        // capture changes its id (its version is in it), so it has no 3.x answer to compare.
        let only_3x: Vec<&String> =
            theirs.keys().filter(|id| seen.contains(id.as_str()) && !ours.contains_key(*id)).collect();
        let only_4: Vec<&String> = ours.keys().filter(|id| !theirs.contains_key(*id)).collect();
        let no_row: Vec<&String> = theirs.keys().filter(|id| !seen.contains(id.as_str())).collect();
        let both = theirs.keys().filter(|id| ours.contains_key(*id)).count();
        eprintln!("3.x had {}, we have {}, both {both}", theirs.len(), ours.len());
        eprintln!("3.x only ({}): {only_3x:?}", only_3x.len());
        eprintln!("4.0 only ({}): {only_4:?}", only_4.len());
        eprintln!("3.x ids with no row in 4.0 ({}): {no_row:?}", no_row.len());
        assert!(only_3x.is_empty(), "icons 3.x had and 4.0 lacks");
    }
}

#[test]
fn an_icon_with_no_alpha_takes_its_mask_and_without_one_is_no_icon() {
    // Two BGRA pixels, alpha 0 in both: an icon from before alpha channels.
    let old = vec![1, 2, 3, 0, 4, 5, 6, 0];
    // Mask black where drawn, white where transparent.
    let mask = vec![0, 0, 0, 0, 255, 255, 255, 0];
    assert_eq!(icon_pixels(old.clone(), &mask), Some(vec![3, 2, 1, 255, 6, 5, 4, 0]));
    // The mask could not be read: a fully transparent icon would hide the
    // row's letter tile, so there is no icon.
    assert_eq!(icon_pixels(old, &[]), None);
    // An icon with alpha needs no mask.
    assert_eq!(icon_pixels(vec![1, 2, 3, 128], &[]), Some(vec![3, 2, 1, 128]));
    assert_eq!(icon_pixels(Vec::new(), &mask), None);
}
