//! What Windows reads in the two programs themselves (`tools/resource.rs`).
#![cfg(windows)]
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::UI::Shell::ExtractIconExW;
use windows::core::HSTRING;

const EXE: &str = env!("CARGO_BIN_EXE_Prune");

fn said(key: &str) -> String {
    let file = HSTRING::from(EXE);
    // SAFETY: the buffer is as long as Windows says; what comes back points into it.
    unsafe {
        let mut block = vec![0u8; GetFileVersionInfoSizeW(&file, None) as usize];
        GetFileVersionInfoW(&file, None, block.len() as u32, block.as_mut_ptr().cast()).unwrap();
        let (mut at, mut length) = (std::ptr::null_mut(), 0);
        let path = HSTRING::from(format!(r"\StringFileInfo\040904B0\{key}"));
        assert!(VerQueryValueW(block.as_ptr().cast(), &path, &mut at, &mut length).as_bool(), "{key}");
        String::from_utf16_lossy(std::slice::from_raw_parts(at.cast::<u16>(), length as usize - 1))
    }
}

#[test]
fn explorer_and_task_manager_read_prune_and_its_version() {
    assert_eq!(said("FileDescription"), "Prune");
    assert_eq!(said("ProductName"), "Prune");
    assert_eq!(said("CompanyName"), "Prune");
    assert_eq!(said("FileVersion"), env!("CARGO_PKG_VERSION"));
    assert_eq!(said("OriginalFilename"), "Prune.exe");
}

#[test]
fn the_program_has_an_icon_and_asks_for_no_more_rights_than_it_is_given() {
    // SAFETY: only counts the icons.
    assert_eq!(unsafe { ExtractIconExW(&HSTRING::from(EXE), -1, None, None, 0) }, 1);
    let bytes = std::fs::read(EXE).unwrap();
    let has = |words: &str| bytes.windows(words.len()).any(|w| w == words.as_bytes());
    assert!(has(r#"level="asInvoker""#) && has("Common-Controls") && has("longPathAware"));
}
