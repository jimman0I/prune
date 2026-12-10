//! The dialog layer's closing rules (`ModalOverlay.render.test.jsx`'s
//! behaviour cases, as state).
use prune_app::dialog::Overlay;

#[derive(Debug, Clone, PartialEq)]
enum M {
    Close,
}

#[test]
fn closes_on_escape() {
    let o = Overlay::new("Uninstall Thing", M::Close);
    assert_eq!(o.escape(), Some(M::Close));
    assert_eq!(o.label, "Uninstall Thing");
}

#[test]
fn escape_ignored_while_busy() {
    let busy = Overlay { dismissible: false, close_on_backdrop: true, ..Overlay::new("Removing", M::Close) };
    assert_eq!(busy.escape(), None);
    assert_eq!(busy.backdrop(), None, "nor the scrim, even when asked to");
}

#[test]
fn does_not_close_when_the_backdrop_is_clicked_unless_asked_to() {
    let o = Overlay::new("x", M::Close);
    assert_eq!(o.backdrop(), None);
    let asked = Overlay { close_on_backdrop: true, ..o };
    assert_eq!(asked.backdrop(), Some(M::Close));
}

#[test]
fn a_dialog_that_cannot_be_closed_answers_nothing() {
    let o: Overlay<M> = Overlay { label: "x".into(), on_close: None, dismissible: true, close_on_backdrop: true };
    assert_eq!((o.escape(), o.backdrop()), (None, None));
}
