//! Keeps the chosen icon where Prune shows one: its window and the taskbar,
//! the tray, its own title bar, and its shortcuts.

use super::*;
use crate::appicon::{self, Design, Look};

impl App {
    fn look(&self, light: bool) -> Look {
        Look { design: Design::of(&self.settings), accent: appicon::accent_of(&self.settings), light }
    }

    /// The icon wanted on the taskbar and in the tray.
    pub fn taskbar_icon(&self) -> Look {
        self.look(self.taskbar_light)
    }

    /// The icon wanted inside Prune, on the app's own theme.
    pub fn logo_look(&self) -> Look {
        let look = self.look(!self.dark);
        // The dark one would vanish into a dark title bar.
        match (look.design, look.light) {
            (Design::DarkSolid, false) => Look { design: Design::WhiteSolid, ..look },
            _ => look,
        }
    }

    /// Whether the icon is the one Prune ships with.
    pub(super) fn icon_as_shipped(&self) -> bool {
        let look = self.taskbar_icon();
        look.design == Design::Today && look.accent.is_none()
    }

    /// Puts the icon out where it has changed. Until the tray is there nothing
    /// is put out, so a start costs nothing before the first frame.
    pub(super) fn follow_icon(&mut self) {
        let look = self.taskbar_icon();
        if !self.chores_done || self.icon_out == Some(look) {
            return;
        }
        // As shipped and never changed: only a shortcut may be left over.
        let untouched = self.icon_out.is_none() && self.icon_as_shipped();
        self.icon_out = Some(look);
        if !untouched {
            #[cfg(windows)]
            if let Some(h) = self.hwnd {
                appicon::set_window_icons(h, look);
            }
            if let Some(tray) = &self.tray {
                tray.show(appicon::pixels(look, 32), 32);
            }
        }
        let shortcuts = self.shortcuts.clone();
        let dir = self.settings_path.as_ref().and_then(|p| p.parent()).map(|p| p.join("icons"));
        let (Some(dir), Ok(exe), false) = (dir, std::env::current_exe(), shortcuts.is_empty()) else { return };
        std::thread::spawn(move || appicon::point_shortcuts(&shortcuts, &exe, &dir, look));
    }
}
