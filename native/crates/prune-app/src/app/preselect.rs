//! The choices Prune would take: found once for each new result, so they can be
//! marked. Simple arrives with them ticked too, and an untick then stays.
//! Ticked is only chosen; the screen's own button and its question stay.
use prune_core::advice::downloads_copies;
use prune_core::interface::{self, Mode};

use super::App;
use crate::screen::Screen;

impl App {
    pub(super) fn preselect(&mut self) {
        let simple = interface::mode(&self.settings) == Mode::Simple;
        match self.screen {
            Screen::Duplicates => {
                let list = &mut self.duplicates;
                if list.advised || list.found.is_none() {
                    return;
                }
                let extra = downloads_copies(list.groups(), &self.downloads);
                if simple && list.selected.is_empty() {
                    list.selected.extend(extra.iter().cloned());
                }
                list.recommended = extra.into_iter().collect();
                list.advised = true;
            }
            Screen::Updates => {
                let list = &mut self.updates;
                if simple && !list.advised && !list.rows.is_empty() && list.chosen() == 0 {
                    list.tick_small();
                    list.advised = true;
                }
            }
            Screen::Organizer => {
                let list = &mut self.organizer;
                if simple && !list.advised && !list.rows.is_empty() && list.chosen() == 0 {
                    list.tick_all();
                    list.advised = true;
                }
            }
            _ => {}
        }
    }
}
