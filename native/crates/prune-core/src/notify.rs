//! Windows notifications. Windows shows one only for a program it can name: the
//! Start menu entry the installer makes carries [`APP_ID`], the id 3.x has
//! always had. A copy that was never installed has none, and is refused.
pub const APP_ID: &str = "com.jimman0i.prune";

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // No control character may stand in XML.
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The notification as Windows wants it written.
pub fn toast_xml(title: &str, body: &str) -> String {
    let (title, body) = (escaped(title), escaped(body));
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{title}</text><text>{body}</text></binding></visual></toast>"
    )
}

/// Names this process to Windows, so its windows belong to the pinned Prune and
/// its notifications are Prune's. Before the first window.
#[cfg(windows)]
pub fn name_process() {
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    // SAFETY: a plain call with a string that outlives it.
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(&windows::core::HSTRING::from(APP_ID)) };
}

#[cfg(not(windows))]
pub fn name_process() {}

/// A notification that was shown. Windows tells of a click on it only while this
/// is kept.
#[cfg(windows)]
pub struct Shown {
    _toast: windows::UI::Notifications::ToastNotification,
}

/// Whether Windows would show one of Prune's. The person may have switched them
/// off. Of a program that has never shown any, Windows answers "Element not
/// found" -- the same as of an id it does not know, which it would drop without
/// a word; the Start menu entry tells the two apart.
#[cfg(windows)]
fn may_show(
    setting: windows::core::Result<windows::UI::Notifications::NotificationSetting>,
    installed: impl FnOnce() -> bool,
) -> windows::core::Result<bool> {
    const NEVER_SHOWN: windows::core::HRESULT = windows::Win32::Foundation::ERROR_NOT_FOUND.to_hresult();
    match setting {
        Ok(setting) => Ok(setting == windows::UI::Notifications::NotificationSetting::Enabled),
        Err(e) if e.code() == NEVER_SHOWN => Ok(installed()),
        Err(e) => Err(e),
    }
}

/// Whether a Start menu entry carries this id.
#[cfg(windows)]
fn in_start_menu(id: &str) -> bool {
    use windows::Win32::System::Com::IBindCtx;
    use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName};
    let _mta = crate::programs::loader::KeepMta::hold();
    let name = windows::core::HSTRING::from(format!("shell:AppsFolder\\{id}"));
    // SAFETY: the name outlives the call; the item is released on drop.
    unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&name, None::<&IBindCtx>) }.is_ok()
}

/// Shows one; `clicked` runs on a thread of Windows' own.
#[cfg(windows)]
pub fn show(title: &str, body: &str, clicked: impl Fn() + Send + 'static) -> Result<Shown, String> {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
    use windows::core::HSTRING;
    let shown = || -> windows::core::Result<Option<Shown>> {
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?;
        if !may_show(notifier.Setting(), || in_start_menu(APP_ID))? {
            return Ok(None);
        }
        let xml = XmlDocument::new()?;
        xml.LoadXml(&HSTRING::from(toast_xml(title, body)))?;
        let toast = ToastNotification::CreateToastNotification(&xml)?;
        toast.Activated(&TypedEventHandler::new(move |_, _| {
            clicked();
            Ok(())
        }))?;
        notifier.Show(&toast)?;
        Ok(Some(Shown { _toast: toast }))
    };
    shown().map_err(|e| e.to_string())?.ok_or_else(|| "Notifications are off for Prune.".into())
}

#[cfg(not(windows))]
pub struct Shown;

#[cfg(not(windows))]
pub fn show(_: &str, _: &str, _: impl Fn() + Send + 'static) -> Result<Shown, String> {
    Err("Notifications are not supported here.".into())
}

#[cfg(all(test, windows))]
mod tests {
    use windows::UI::Notifications::NotificationSetting;
    use windows::Win32::Foundation::{E_ACCESSDENIED, ERROR_NOT_FOUND};
    use windows::core::Error;

    use super::{in_start_menu, may_show};

    fn unasked() -> bool {
        panic!("the Start menu was looked at")
    }

    #[test]
    fn what_the_person_chose_is_what_happens() {
        assert_eq!(may_show(Ok(NotificationSetting::Enabled), unasked), Ok(true));
        assert_eq!(may_show(Ok(NotificationSetting::DisabledForApplication), unasked), Ok(false));
        assert_eq!(may_show(Ok(NotificationSetting::DisabledForUser), unasked), Ok(false));
    }

    #[test]
    fn the_first_one_ever_is_shown_by_an_installed_copy_only() {
        let never = || Err(Error::from_hresult(ERROR_NOT_FOUND.to_hresult()));
        assert_eq!(may_show(never(), || true), Ok(true));
        assert_eq!(may_show(never(), || false), Ok(false));
    }

    #[test]
    fn another_failure_is_a_failure() {
        assert!(may_show(Err(Error::from_hresult(E_ACCESSDENIED)), unasked).is_err());
    }

    #[test]
    fn an_id_nothing_carries_is_not_in_the_start_menu() {
        assert!(!in_start_menu("com.jimman0i.prune-test.nobody"));
    }

    #[test]
    #[ignore = "needs a desktop Windows; a build server may have no such entry"]
    fn an_id_an_entry_carries_is_in_the_start_menu() {
        assert!(in_start_menu("Microsoft.Windows.Explorer"));
    }
}
