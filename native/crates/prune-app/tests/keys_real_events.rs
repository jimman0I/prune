//! The keyboard as iced delivers it, not as the tests hand-build it: the
//! Escape tests passed while no real Escape press ever reached a dialog.

use iced::keyboard::{self, Key, Location, Modifiers, key::Named};
use prune_app::app::KeyInput;

fn pressed(key: Key) -> keyboard::Event {
    keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    }
}

#[test]
fn escape_is_read_from_a_real_key_event() {
    let k = KeyInput::from_event(&pressed(Key::Named(Named::Escape))).expect("Escape is a key the app reads");
    assert_eq!(k.key, "Escape");
}

#[test]
fn the_other_named_keys_still_read() {
    for (named, text) in [(Named::Tab, "Tab"), (Named::Enter, "Enter"), (Named::ArrowDown, "ArrowDown")] {
        assert_eq!(KeyInput::from_event(&pressed(Key::Named(named))).unwrap().key, text);
    }
    assert!(KeyInput::from_event(&pressed(Key::Named(Named::F5))).is_none());
}
