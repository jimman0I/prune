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

/// Shows one; `clicked` runs on a thread of Windows' own.
#[cfg(windows)]
pub fn show(title: &str, body: &str, clicked: impl Fn() + Send + 'static) -> Result<Shown, String> {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager};
    use windows::core::HSTRING;
    let shown = || -> windows::core::Result<Option<Shown>> {
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?;
        // Refuses an id no Start menu entry carries; the person may have
        // switched Prune's notifications off as well.
        if notifier.Setting()? != NotificationSetting::Enabled {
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
