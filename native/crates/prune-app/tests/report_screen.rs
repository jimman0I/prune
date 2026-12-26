//! The Storage report screen. Its effects are looked at, never carried out: no
//! drive is walked, nothing is written and nothing is put on the clipboard.
use std::sync::Arc;

use prune_app::app::{App, Message, Startup};
use prune_app::report::{Effect, Msg, Sheet};
use prune_app::screen::Screen;
use prune_core::storage_report::Report;

fn report(folder: &str) -> Arc<Report> {
    Arc::new(Report { root: "C:\\".into(), biggest: vec![(folder.into(), 3 << 30)], ..Report::default() })
}

#[test]
fn a_report_is_made_once_at_a_time_and_a_cancelled_one_is_dropped() {
    let mut s = Sheet::default();
    s.update(Msg::Target("D:\\".into()));
    let effects = s.update(Msg::Make);
    let [Effect::Make { run, root, cancel }] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(root, "D:\\");
    assert!(s.busy && s.update(Msg::Make).is_empty());
    s.update(Msg::Cancel);
    assert!(!s.busy && cancel.is_cancelled());
    let old = *run;
    let effects = s.update(Msg::Make);
    let [Effect::Make { run, .. }] = &effects[..] else { panic!("{effects:?}") };
    let now = *run;
    s.update(Msg::Made(old, Ok(report("C:\\old"))));
    assert!(s.busy && s.report.is_none());
    s.update(Msg::Made(now, Err("no".into())));
    assert!(!s.busy && s.failed.as_deref() == Some("no"));
}

#[test]
fn there_is_nothing_to_share_before_there_is_a_report() {
    let mut s = Sheet::default();
    // A shared copy does not name the person unless they say so.
    assert!(s.hide);
    assert!(s.update(Msg::Save).is_empty() && s.update(Msg::Copy).is_empty() && s.update(Msg::Show).is_empty());
    let effects = s.update(Msg::Make);
    let [Effect::Make { run, .. }] = &effects[..] else { panic!("{effects:?}") };
    let run = *run;
    s.update(Msg::Made(run, Ok(report("C:\\a"))));
    assert!(matches!(s.update(Msg::Save)[..], [Effect::Save]));
    assert!(matches!(s.update(Msg::Copy)[..], [Effect::Copy]));
    s.update(Msg::Saved(Ok(Some("X:/r.html".into()))));
    assert!(matches!(&s.update(Msg::Show)[..], [Effect::Reveal(p)] if p == "X:/r.html"));
    // A dialog closed without a name changes nothing.
    s.update(Msg::Saved(Ok(None)));
    assert_eq!(s.saved.as_deref(), Some("X:/r.html"));
}

#[test]
fn the_screen_hides_the_name_until_asked_not_to() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleStorageReport", true.into());
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::StorageReport));
    assert!(!a.report().busy && a.report().report.is_none());
    let _ = a.update(Message::StorageReport(Msg::Make));
    let run = a.report().run();
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\sample".into());
    let _ = a.update(Message::StorageReport(Msg::Made(run, Ok(report(&format!("{home}\\Videos"))))));
    let words = |a: &App| -> Vec<String> {
        a.access_snapshot().page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned)).collect()
    };
    let shown = words(&a);
    if std::env::var("USERPROFILE").is_ok() {
        assert!(shown.iter().any(|w| w.starts_with("%USERPROFILE%\\Videos")), "{shown:?}");
        let _ = a.update(Message::StorageReport(Msg::Hide(false)));
        let shown = words(&a);
        assert!(shown.iter().any(|w| w.starts_with(&home)), "{shown:?}");
    }
}
