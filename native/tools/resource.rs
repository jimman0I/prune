// What Windows reads in a program itself: its icon, the version block that
// Explorer and Task Manager show, and the manifest. Shared by the build scripts of
// `prune-app` and `prune-cli`, which `include!` it.
//
// 3.x had these from its packager. Here they are written as a `.res` file, which
// the linker takes as it is, so no resource compiler and no build dependency is
// needed, and what is tested is what is shipped.
use std::path::Path;
use std::{env, fs};

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const RT_MANIFEST: u16 = 24;
/// English (United States), as 3.x's.
const LANGUAGE: u16 = 0x0409;

/// `asInvoker`: Prune starts without administrator rights and asks for them where
/// they are needed. The rest is what a program of today declares.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
  </windowsSettings></application>
  <dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
</assembly>
"#;

fn pad(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}

fn words(out: &mut Vec<u8>, words: &[u16]) {
    out.extend(words.iter().flat_map(|w| w.to_le_bytes()));
}

fn entry(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    pad(out);
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    words(out, &[0xFFFF, kind, 0xFFFF, name]);
    // Data version, memory flags (moveable, pure), language, then two unused.
    out.extend(0u32.to_le_bytes());
    words(out, &[0x1030, LANGUAGE]);
    out.extend([0u8; 8]);
    out.extend(data);
}

/// One node of a version block: its length, its value's, its kind, its key, its
/// value and what is under it.
fn node(key: &str, value: &[u8], text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    let length = if text { value.len() / 2 } else { value.len() };
    words(&mut out, &[0, length as u16, u16::from(text)]);
    words(&mut out, &key.encode_utf16().chain([0]).collect::<Vec<_>>());
    pad(&mut out);
    out.extend(value);
    for child in children {
        pad(&mut out);
        out.extend(child);
    }
    let whole = (out.len() as u16).to_le_bytes();
    out[..2].copy_from_slice(&whole);
    out
}

fn version_block(description: &str, file: &str) -> Vec<u8> {
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let part = |i: usize| version.split(['.', '-']).nth(i).and_then(|p| p.parse::<u16>().ok()).unwrap_or(0);
    let mut fixed = Vec::new();
    let numbers = [u32::from(part(0)) << 16 | u32::from(part(1)), u32::from(part(2)) << 16];
    // Signature, structure version, file and product version, the flags' mask, no
    // flags, Windows, a program, no subtype, no date.
    for n in [0xFEEF_04BD, 0x1_0000, numbers[0], numbers[1], numbers[0], numbers[1], 0x3F, 0, 0x4_0004, 1, 0, 0, 0] {
        fixed.extend(u32::to_le_bytes(n));
    }
    let said = |key: &str, value: &str| {
        let value: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        node(key, &value, true, &[])
    };
    let table = node("040904B0", &[], true, &[
        said("CompanyName", "Prune"),
        said("FileDescription", description),
        said("FileVersion", &version),
        said("InternalName", file.trim_end_matches(".exe")),
        said("LegalCopyright", "Copyright \u{a9} 2026 Prune"),
        said("OriginalFilename", file),
        said("ProductName", "Prune"),
        said("ProductVersion", &version),
    ]);
    let mut translation = Vec::new();
    words(&mut translation, &[LANGUAGE, 1200]);
    let variables = node("VarFileInfo", &[], true, &[node("Translation", &translation, false, &[])]);
    node("VS_VERSION_INFO", &fixed, false, &[node("StringFileInfo", &[], true, &[table]), variables])
}

/// The icon file's pictures, each its own resource, and the directory that names
/// them by number instead of by place.
fn icon(out: &mut Vec<u8>, ico: &[u8]) {
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut directory = ico[..6].to_vec();
    for i in 0..count {
        let at = &ico[6 + usize::from(i) * 16..][..16];
        let number = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap()) as usize;
        entry(out, RT_ICON, i + 1, &ico[number(&at[12..])..][..number(&at[8..12])]);
        directory.extend(&at[..12]);
        words(&mut directory, &[i + 1]);
    }
    entry(out, RT_GROUP_ICON, 1, &directory);
}

/// Gives the program `file` its icon, version block and manifest.
fn stamp(file: &str, description: &str, ico: &str) {
    println!("cargo:rerun-if-changed={ico}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../tools/resource.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let mut res = Vec::new();
    // The empty entry every such file starts with.
    res.extend([0u32, 32].iter().flat_map(|n| n.to_le_bytes()));
    words(&mut res, &[0xFFFF, 0, 0xFFFF, 0]);
    res.extend([0u8; 16]);
    icon(&mut res, &fs::read(ico).unwrap());
    entry(&mut res, RT_VERSION, 1, &version_block(description, file));
    entry(&mut res, RT_MANIFEST, 1, MANIFEST.as_bytes());
    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("prune.res");
    fs::write(&path, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
}
