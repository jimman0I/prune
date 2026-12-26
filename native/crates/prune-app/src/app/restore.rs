//! The Restore points screen in the app. Windows only tells an administrator, so
//! nothing is asked until a press, unless Prune already has the rights.
use std::sync::Arc;

use iced::Task;
use prune_core::restore_points::Answer;
use prune_core::uninstall::elevate::{self, ElevatedRequest, Elevation};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;
use crate::restore::{Effect, Msg, Problem, access};

impl App {
    pub fn restore_points(&self) -> &crate::restore::Restore {
        &self.restore
    }

    pub(super) fn restore_access(&self) -> Laid<Message> {
        let items = access::page(&self.restore, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::RestorePoints)).collect(), self.screen.key())
    }

    pub(super) fn restore_opened(&mut self) -> Task<Message> {
        if self.elevated && self.restore.found.is_none() {
            return self.restore_update(Msg::Show);
        }
        Task::none()
    }

    pub(super) fn restore_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.restore.update(msg);
        Task::batch(effects.into_iter().map(|Effect::Run(delete)| run(delete).map(Message::RestorePoints)))
    }
}

/// On a thread of its own: it waits on the person and then on Windows.
fn run(delete: Vec<u32>) -> Task<Msg> {
    let work = move || {
        let value = elevate::run(&ElevatedRequest::RestorePoints { delete }).map_err(|e| match e {
            Elevation::Cancelled => Problem::Declined,
            Elevation::Failed(why) => Problem::Failed(why),
        })?;
        serde_json::from_value::<Answer>(value).map(Arc::new).map_err(|e| Problem::Failed(e.to_string()))
    };
    answered(work, || Err(Problem::Failed(PANICKED.into()))).map(Msg::Done)
}
