//! Rows, comfortable (as before) or compact, in every list.
//!
//! One test: how tall rows are is one switch for the whole program.

use prune_app::app::{App, Message};
use prune_app::applications::grid::row_height;
use prune_app::density;
use prune_app::render::{Options, settings_app};
use prune_app::settings::Msg;
use prune_app::settings::blocks::{Block, Control};
use prune_app::settings::fixture::Shot;
use prune_core::programs::model::Program;
use serde_json::json;

fn rows(app: &App) -> Vec<(String, bool, Msg)> {
    let panels = prune_app::settings::tabs::panels(app.settings_page(), &app.settings_ctx());
    panels
        .into_iter()
        .flat_map(|p| p.0)
        .find_map(|(_, b)| match b {
            Block::Row(r) if r.title == "Rows" => match r.control {
                Some(Control::Chips(all)) => Some(all.into_iter().map(|c| (c.word, c.on, c.msg)).collect()),
                _ => None,
            },
            _ => None,
        })
        .expect("no Rows choice on Appearance")
}

#[test]
fn compact_rows_are_shorter_and_comfortable_ones_are_as_before() {
    let mut app = settings_app(Shot::Appearance, &Options::default());
    let program = Program { install_location: Some("C:\\x".into()), ..Program::default() };
    let words = |app: &App| rows(app).into_iter().map(|(w, on, _)| (w, on)).collect::<Vec<_>>();
    assert_eq!(words(&app), [("Comfortable".to_string(), true), ("Compact".to_string(), false)]);
    assert!(!density::compact());
    assert_eq!((row_height(&program), density::row(48.0), density::pad(12.0)), (50.5, 48.0, 12.0));

    let compact = rows(&app)[1].2.clone();
    let _ = app.update(Message::Settings(compact));
    assert!(density::compact() && rows(&app)[1].1);
    assert_eq!(app.settings().rest["rowHeight"], json!("compact"));
    // Two lines of words still fit in the shortest of them.
    assert_eq!((row_height(&program), density::row(48.0), density::pad(12.0)), (40.0, 38.0, 6.0));

    let _ = app.update(Message::Settings(Msg::Set("rowHeight", json!("tiny"))));
    assert!(!density::compact(), "a word Prune does not know is the usual height");
    assert_eq!(row_height(&program), 50.5);
}
