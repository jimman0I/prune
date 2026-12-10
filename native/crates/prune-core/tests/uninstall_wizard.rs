//! Answering an uninstaller's own wizard (`wizardAutomation.test.js`), plus
//! the observer pressing Next on a real dialog this test makes (off-screen,
//! no taskbar button) in its own process.
use std::sync::mpsc;
use std::time::Duration;

use prune_core::uninstall::wizard::decide::{
    Action, Button, Choice, Handover, Snapshot, State, Window, classify_button, decide, display_label, normalize_label,
};
use prune_core::uninstall::wizard::{WizardEvent, observe};

fn button(id: &str, name: &str) -> Button {
    Button { id: id.into(), name: name.into(), automation_id: "0".into(), enabled: true }
}
fn off(mut b: Button) -> Button {
    b.enabled = false;
    b
}
fn with_id(mut b: Button, id: &str) -> Button {
    b.automation_id = id.into();
    b
}
fn choice(id: &str, name: &str, checked: bool) -> Choice {
    Choice { id: id.into(), name: name.into(), checked, enabled: true }
}
fn win() -> Window {
    Window { hwnd: 1, title: "Foo Uninstall".into(), class_name: "Wizard".into(), enabled: true, ..Window::default() }
}
fn step(windows: Vec<Window>, state: &State) -> (Action, State) {
    decide(&Snapshot { windows }, state)
}
fn first(windows: Vec<Window>) -> Action {
    step(windows, &State::default()).0
}
fn invoked(a: &Action) -> &str {
    match a {
        Action::Invoke { id, .. } => id,
        other => panic!("not a press: {other:?}"),
    }
}
fn handed(a: &Action) -> Handover {
    match a {
        Action::Handover { reason, .. } => *reason,
        other => panic!("not a handover: {other:?}"),
    }
}

// ------------------------------------------------------------ the words

#[test]
fn reads_labels_the_way_they_look_on_screen() {
    assert_eq!(normalize_label("&Next >"), "next");
    assert_eq!(normalize_label("< &Back"), "back");
    assert_eq!(normalize_label("Uninstall..."), "uninstall");
    assert_eq!(normalize_label("Save && Exit"), "save & exit");
    assert_eq!(normalize_label("Folder:"), "folder");
    assert_eq!(display_label("&Next >"), "Next");
}

#[test]
fn knows_go_stop_and_neutral_words_and_the_win32_ids_only_in_a_real_dialog() {
    assert_eq!(classify_button(&button("", "Uninstall"), ""), "go");
    assert_eq!(classify_button(&button("", "Restart now"), ""), "stop");
    assert_eq!(classify_button(&button("", "Show details"), ""), "neutral");
    assert_eq!(classify_button(&with_id(button("", "Ja"), "6"), "#32770"), "go");
    assert_eq!(classify_button(&with_id(button("", "Nein"), "7"), "#32770"), "stop");
    assert_eq!(classify_button(&with_id(button("", "Ja"), "6"), "WindowsForms10.Window"), "unknown");
}

// ---------------------------------------------------------- the decider

#[test]
fn presses_next_on_an_ordinary_page_and_never_cancel() {
    let a = first(vec![Window {
        buttons: vec![off(button("b", "< Back")), button("n", "&Next >"), button("c", "Cancel")],
        ..win()
    }]);
    assert_eq!(a, Action::Invoke { id: "n".into(), label: "Next".into(), window: "Foo Uninstall".into() });
}

#[test]
fn prefers_the_strongest_go_word_when_there_are_several() {
    let a = first(vec![Window {
        buttons: vec![button("n", "Next"), button("u", "Uninstall"), button("c", "Cancel")],
        ..win()
    }]);
    assert_eq!(invoked(&a), "u");
}

#[test]
fn answers_a_localized_message_box_by_its_control_ids() {
    let page = Window {
        class_name: "#32770".into(),
        buttons: vec![with_id(button("y", "&Ja"), "6"), with_id(button("n", "&Nein"), "7")],
        ..win()
    };
    assert_eq!(invoked(&first(vec![page])), "y");
}

#[test]
fn works_on_the_popup_not_the_wizard_it_disabled() {
    let wizard = Window { hwnd: 1, enabled: false, buttons: vec![button("n", "Next")], ..win() };
    let popup =
        Window { hwnd: 2, class_name: "#32770".into(), buttons: vec![with_id(button("ok", "OK"), "1")], ..win() };
    assert_eq!(invoked(&first(vec![wizard, popup])), "ok");
}

#[test]
fn waits_on_a_progress_page_where_only_cancel_or_show_details_can_be_pressed() {
    let page =
        Window { buttons: vec![button("d", "Show details"), button("c", "Cancel"), off(button("n", "Next"))], ..win() };
    assert_eq!(first(vec![page]), Action::Wait);
    assert_eq!(first(vec![]), Action::Wait);
    let data = Window {
        texts: vec!["Removing data files and settings...".into()],
        buttons: vec![button("c", "Cancel")],
        ..win()
    };
    assert_eq!(first(vec![data]), Action::Wait, "a progress page that mentions data");
}

#[test]
fn chooses_remove_on_a_modify_repair_remove_page_before_pressing_next() {
    let mut page = Window {
        radios: vec![choice("m", "Modify", true), choice("r", "Repair", false), choice("x", "Remove", false)],
        buttons: vec![button("n", "Next >"), button("c", "Cancel")],
        ..win()
    };
    assert!(matches!(first(vec![page.clone()]), Action::Select { id, .. } if id == "x"));
    page.radios[0].checked = false;
    page.radios[2].checked = true;
    assert_eq!(invoked(&first(vec![page])), "n");
}

#[test]
fn chooses_restart_later_and_unticks_restart_now_and_website_boxes() {
    let mut page = Window {
        radios: vec![choice("now", "Yes, restart now", true), choice("later", "No, I will restart later", false)],
        checkboxes: vec![choice("web", "Visit our website", true), choice("keep", "Create a log file", true)],
        buttons: vec![button("f", "&Finish")],
        ..win()
    };
    assert!(matches!(first(vec![page.clone()]), Action::Toggle { id, .. } if id == "web"));
    page.checkboxes[0].checked = false;
    assert!(matches!(first(vec![page.clone()]), Action::Select { id, .. } if id == "later"));
    page.radios[1].checked = true;
    assert_eq!(invoked(&first(vec![page])), "f");
}

#[test]
fn hands_back_a_question_about_the_persons_own_data_or_settings() {
    let page = Window {
        texts: vec!["Do you want to keep your settings and saved games?".into()],
        buttons: vec![button("y", "Yes"), button("n", "No")],
        ..win()
    };
    assert_eq!(
        first(vec![page]),
        Action::Handover { reason: Handover::Personal, window: "Foo Uninstall".into(), hwnd: 1 }
    );
    let boxed = Window {
        checkboxes: vec![choice("p", "Also remove my preferences", false)],
        buttons: vec![button("u", "Uninstall")],
        ..win()
    };
    assert_eq!(handed(&first(vec![boxed])), Handover::Personal);
}

#[test]
fn hands_back_a_page_that_wants_something_typed() {
    assert_eq!(
        handed(&first(vec![Window { edits: 1, buttons: vec![button("n", "Next")], ..win() }])),
        Handover::Typing
    );
}

#[test]
fn hands_back_a_button_it_does_not_know_even_beside_one_it_does() {
    let a = first(vec![Window { buttons: vec![button("n", "Next"), button("s", "Send report")], ..win() }]);
    assert_eq!(handed(&a), Handover::UnknownButton);
    let b = first(vec![Window { buttons: vec![button("r", "Retry"), button("i", "Ignore")], ..win() }]);
    assert_eq!(handed(&b), Handover::UnknownChoice);
}

#[test]
fn hands_back_radio_choices_it_cannot_read() {
    let page = Window {
        radios: vec![choice("a", "Typical", true), choice("b", "Custom", false)],
        buttons: vec![button("n", "Next")],
        ..win()
    };
    assert_eq!(handed(&first(vec![page])), Handover::UnknownChoice);
}

#[test]
fn hands_back_a_window_it_is_not_allowed_to_press() {
    assert_eq!(
        handed(&first(vec![Window { cannot_control: true, buttons: vec![button("n", "Next")], ..win() }])),
        Handover::Elevated
    );
}

#[test]
fn gives_up_on_a_page_that_keeps_coming_back() {
    let page = Window { texts: vec!["Close Foo first.".into()], buttons: vec![button("ok", "OK")], ..win() };
    let mut state = State::default();
    for _ in 0..3 {
        let (a, next) = step(vec![page.clone()], &state);
        assert_eq!(invoked(&a), "ok");
        state = next;
    }
    assert_eq!(handed(&step(vec![page], &state).0), Handover::Loop);
}

#[test]
fn gives_up_after_thirty_presses() {
    let mut state = State::default();
    for i in 0..30 {
        let page = Window { title: format!("Page {i}"), buttons: vec![button("n", "Next")], ..win() };
        let (a, next) = step(vec![page], &state);
        assert_eq!(invoked(&a), "n");
        state = next;
    }
    assert_eq!(
        handed(&step(vec![Window { title: "Page 31".into(), buttons: vec![button("n", "Next")], ..win() }], &state).0),
        Handover::TooMany
    );
}

#[test]
fn never_changes_the_state_it_was_given() {
    let state = State::default();
    let _ = step(vec![Window { buttons: vec![button("n", "Next")], ..win() }], &state);
    assert_eq!(state, State::default());
}

// ---------------------------------------------------------- the observer

#[cfg(windows)]
mod live {
    use std::sync::atomic::{AtomicIsize, Ordering};

    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        DLGTEMPLATE, DialogBoxIndirectParamW, EndDialog, PostMessageW, WM_COMMAND, WM_INITDIALOG,
    };

    pub static DIALOG: AtomicIsize = AtomicIsize::new(0);

    unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wparam: WPARAM, _: LPARAM) -> isize {
        if msg == WM_INITDIALOG {
            DIALOG.store(hwnd.0 as isize, Ordering::SeqCst);
            return 1;
        }
        if msg == WM_COMMAND {
            let id = (wparam.0 & 0xFFFF) as isize;
            if id == 1 || id == 2 {
                // SAFETY: this dialog's own handle.
                let _ = unsafe { EndDialog(hwnd, id) };
                return 1;
            }
        }
        0
    }

    fn text(out: &mut Vec<u16>, s: &str) {
        out.extend(s.encode_utf16());
        out.push(0);
    }

    /// A classic `#32770` dialog, "Foo Uninstall", with IDOK "Next >" and
    /// IDCANCEL "Cancel", far off-screen and with no taskbar button. Returns
    /// the id it was closed with.
    pub fn show_dialog() -> isize {
        const WS_POPUP: u32 = 0x8000_0000;
        const WS_CAPTION: u32 = 0x00C0_0000;
        const WS_CHILD: u32 = 0x4000_0000;
        const WS_VISIBLE: u32 = 0x1000_0000;
        const WS_TABSTOP: u32 = 0x0001_0000;
        const WS_EX_TOOLWINDOW: u32 = 0x80;
        const BS_DEFPUSHBUTTON: u32 = 1;
        let mut t: Vec<u16> = Vec::new();
        let push32 = |t: &mut Vec<u16>, v: u32| {
            t.push(v as u16);
            t.push((v >> 16) as u16);
        };
        push32(&mut t, WS_POPUP | WS_CAPTION);
        push32(&mut t, WS_EX_TOOLWINDOW);
        t.extend([2u16, (-30000i16) as u16, (-30000i16) as u16, 160, 60]);
        t.extend([0, 0]); // no menu, the default class
        text(&mut t, "Foo Uninstall");
        for (id, label, style) in [(1u16, "Next >", BS_DEFPUSHBUTTON), (2, "Cancel", 0)] {
            if t.len() % 2 == 1 {
                t.push(0); // DWORD alignment
            }
            push32(&mut t, WS_CHILD | WS_VISIBLE | WS_TABSTOP | style);
            push32(&mut t, 0);
            t.extend([if id == 1 { 50 } else { 105 }, 35, 50, 14, id]);
            t.extend([0xFFFF, 0x0080]); // the Button class
            text(&mut t, label);
            t.push(0); // no creation data
        }
        // SAFETY: a well-formed template that outlives the modal call.
        unsafe { DialogBoxIndirectParamW(None, t.as_ptr() as *const DLGTEMPLATE, None, Some(proc_), LPARAM(0)) }
    }

    /// Closes the dialog with Cancel if nothing pressed Next in time.
    pub fn cancel_after(seconds: u64) {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            let hwnd = DIALOG.load(Ordering::SeqCst);
            if hwnd != 0 {
                // SAFETY: a post to this test's own dialog.
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), WM_COMMAND, WPARAM(2), LPARAM(0)) };
            }
        });
    }
}

#[cfg(windows)]
#[test]
fn observer_presses_next_on_a_test_dialog() {
    let dialog = std::thread::spawn(live::show_dialog);
    live::cancel_after(15);
    let (tx, rx) = mpsc::channel();
    let observer = observe::start(std::process::id(), tx);
    let closed_with = dialog.join().unwrap();
    observer.stop();
    assert_eq!(closed_with, 1, "the observer pressed Next (2 means the 15 s timeout cancelled it)");
    let event = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(
        event,
        WizardEvent::Answered { act: "invoke".into(), label: "Next".into(), window: "Foo Uninstall".into() }
    );
}
