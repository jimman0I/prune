//! Game analyzer: what recorded frame times say about a game, what is limiting
//! it, and tweaks that can be taken back. It only ever reports what was
//! measured; it never predicts a frame rate.
pub mod record;
pub mod tweaks;

use serde::{Deserialize, Serialize};

/// Fewer frames than this say nothing.
const ENOUGH: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub average_fps: f64,
    /// The rate across the slowest one frame in a hundred.
    pub low_fps: f64,
    pub worst_ms: f32,
    /// Frames far longer than usual, which are felt as hitches.
    pub stutters: u32,
}

pub fn stats(frame_ms: &[f32]) -> Option<Stats> {
    if frame_ms.len() < ENOUGH {
        return None;
    }
    let mut sorted = frame_ms.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let rate = |times: &[f32]| 1000.0 * times.len() as f64 / times.iter().map(|t| f64::from(*t)).sum::<f64>();
    let median = sorted[sorted.len() / 2];
    let stutters = sorted.iter().take_while(|t| **t > (median * 2.5).max(25.0)).count();
    Some(Stats {
        average_fps: rate(&sorted),
        low_fps: rate(&sorted[..(sorted.len() / 100).max(1)]),
        worst_ms: sorted[0],
        stutters: stutters as u32,
    })
}

/// How busy the PC was while recording, in percent; `None` when it could not
/// be read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Load {
    pub gpu: Option<f32>,
    /// The busiest processor core.
    pub core: Option<f32>,
    pub memory_free: Option<f32>,
}

/// One recording of one game, with the tweaks that were on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub game: String,
    pub stats: Stats,
    pub load: Load,
    pub refresh: Option<u32>,
    pub on: Vec<tweaks::Tweak>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Gpu,
    Cpu,
    Memory,
    /// Held at this rate by a frame cap or vertical sync.
    Capped(u32),
    Unclear,
}

/// What is holding the rate back, said only when the numbers show it.
pub fn limit(stats: &Stats, load: &Load, refresh: Option<u32>) -> Limit {
    if load.memory_free.is_some_and(|free| free < 8.0) {
        return Limit::Memory;
    }
    if load.gpu.is_some_and(|gpu| gpu >= 95.0) {
        return Limit::Gpu;
    }
    let (Some(gpu), Some(core)) = (load.gpu, load.core) else { return Limit::Unclear };
    if core >= 90.0 && gpu < 85.0 {
        return Limit::Cpu;
    }
    if gpu < 85.0 && core < 90.0 {
        let caps = [Some(30), Some(60), refresh, refresh.map(|hz| hz / 2)];
        let near = |cap: u32| (stats.average_fps - f64::from(cap)).abs() <= f64::from(cap) * 0.015;
        if let Some(cap) = caps.into_iter().flatten().find(|cap| near(*cap)) {
            return Limit::Capped(cap);
        }
    }
    Limit::Unclear
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Within what two runs of the same thing differ by.
    Same,
    Better(u32),
    Worse(u32),
}

/// Two recordings of one game, by their average rate.
pub fn compare(before: &Stats, after: &Stats) -> Verdict {
    let change = (after.average_fps - before.average_fps) / before.average_fps * 100.0;
    match change {
        c if c.abs() < 5.0 => Verdict::Same,
        c if c > 0.0 => Verdict::Better(c.round() as u32),
        c => Verdict::Worse((-c).round() as u32),
    }
}
