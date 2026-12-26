//! What the screen says, for the page and the screen reader alike.
use prune_core::game_analyzer::tweaks::Tweak;
use prune_core::game_analyzer::{Limit, Verdict, compare, limit};

use super::{Analyzer, LENGTH, WAIT};
use crate::disk_map::Ctx;

fn number(c: &Ctx, key: &str, value: impl ToString) -> String {
    c.ta(key, &[("count", value.to_string().into())])
}

pub(super) fn counting(s: &Analyzer, c: &Ctx) -> String {
    match WAIT.checked_sub(s.passed) {
        Some(left) if left > 0 => number(c, "gameAnalyzer.waiting", left),
        _ => number(c, "gameAnalyzer.recording", (WAIT + LENGTH).saturating_sub(s.passed)),
    }
}

/// The measured rates and how busy the PC was.
pub(super) fn measured(s: &Analyzer, c: &Ctx) -> Vec<String> {
    let (Some(stats), Some(capture)) = (s.stats(), &s.capture) else { return Vec::new() };
    let mut out = vec![
        number(c, "gameAnalyzer.average", stats.average_fps.round()),
        number(c, "gameAnalyzer.low", stats.low_fps.round()),
        number(c, "gameAnalyzer.worst", stats.worst_ms.round()),
        number(c, "gameAnalyzer.stutters", stats.stutters),
    ];
    let load = capture.load;
    let loads =
        [("gameAnalyzer.gpu", load.gpu), ("gameAnalyzer.core", load.core), ("gameAnalyzer.memory", load.memory_free)];
    out.extend(loads.into_iter().filter_map(|(key, v)| v.map(|v| number(c, key, v.round()))));
    out
}

pub(super) fn limiting(s: &Analyzer, c: &Ctx) -> Option<String> {
    let capture = s.capture.as_ref()?;
    Some(match limit(&s.stats()?, &capture.load, capture.refresh) {
        Limit::Gpu => c.t("gameAnalyzer.limitGpu"),
        Limit::Cpu => c.t("gameAnalyzer.limitCpu"),
        Limit::Memory => c.t("gameAnalyzer.limitMemory"),
        Limit::Capped(rate) => number(c, "gameAnalyzer.limitCapped", rate),
        Limit::Unclear => c.t("gameAnalyzer.limitUnclear"),
    })
}

pub(super) fn name(tweak: Tweak) -> &'static str {
    match tweak {
        Tweak::BackgroundRecording => "gameAnalyzer.recordingName",
        Tweak::GameMode => "gameAnalyzer.gameModeName",
        Tweak::HighPerformanceGpu => "gameAnalyzer.gpuName",
        Tweak::FullscreenOptimizations => "gameAnalyzer.fullscreenName",
    }
}

pub(super) fn what(tweak: Tweak) -> &'static str {
    match tweak {
        Tweak::BackgroundRecording => "gameAnalyzer.recordingWhat",
        Tweak::GameMode => "gameAnalyzer.gameModeWhat",
        Tweak::HighPerformanceGpu => "gameAnalyzer.gpuWhat",
        Tweak::FullscreenOptimizations => "gameAnalyzer.fullscreenWhat",
    }
}

/// What the runs before and after a tweak showed.
pub(super) fn difference(s: &Analyzer, tweak: Tweak, c: &Ctx) -> Option<String> {
    let (before, after) = s.measured(&s.program()?.name, tweak)?;
    let verdict = compare(&before, &after);
    let (key, percent) = match verdict {
        Verdict::Same => ("gameAnalyzer.same", 0),
        Verdict::Better(p) => ("gameAnalyzer.better", p),
        Verdict::Worse(p) => ("gameAnalyzer.worse", p),
    };
    Some(c.ta(
        key,
        &[
            ("before", before.average_fps.round().to_string().into()),
            ("after", after.average_fps.round().to_string().into()),
            ("percent", percent.to_string().into()),
        ],
    ))
}

/// Where a tweak stands, and the message its button sends, if it has one.
pub(super) fn standing(s: &Analyzer, tweak: Tweak, c: &Ctx) -> (Vec<String>, Option<(String, super::Msg)>) {
    let on = s.on.contains(&tweak);
    let ours = s.journal.applied(tweak, s.exe().unwrap_or_default());
    let mut lines = Vec::new();
    if on {
        lines.push(c.t("gameAnalyzer.on"));
    }
    let button = if ours {
        Some((c.t("gameAnalyzer.undo"), super::Msg::Undo(tweak)))
    } else if on {
        None
    } else {
        Some((c.t("gameAnalyzer.apply"), super::Msg::Apply(tweak)))
    };
    match difference(s, tweak, c) {
        Some(found) => lines.push(found),
        None if ours => lines.push(c.t("gameAnalyzer.again")),
        None => {}
    }
    (lines, button)
}
