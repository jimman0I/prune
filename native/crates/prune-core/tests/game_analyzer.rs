//! Game analyzer: what the frame times say, and tweaks that can be taken back.
//! The registry writes go under a throwaway `HKCU\Software\PruneTest-*` key.
use prune_core::game_analyzer::{Limit, Load, Verdict, compare, limit, stats};

fn load(gpu: f32, core: f32, memory_free: f32) -> Load {
    Load { gpu: Some(gpu), core: Some(core), memory_free: Some(memory_free) }
}

#[test]
fn frame_times_give_the_rate_the_low_and_the_stutters() {
    let even = stats(&[10.0; 200]).unwrap();
    assert_eq!((even.average_fps.round(), even.low_fps.round(), even.stutters), (100.0, 100.0, 0));
    let mut times = vec![10.0; 198];
    times.extend([60.0, 80.0]);
    let hitched = stats(&times).unwrap();
    assert!(hitched.average_fps < 100.0 && hitched.low_fps < 20.0);
    assert_eq!((hitched.stutters, hitched.worst_ms), (2, 80.0));
    // Too few to say anything about.
    assert_eq!(stats(&[10.0; 59]), None);
}

#[test]
fn what_is_limiting_is_said_only_when_it_shows() {
    let at = |fps: f64| stats(&vec![(1000.0 / fps) as f32; 300]).unwrap();
    assert_eq!(limit(&at(90.0), &load(99.0, 50.0, 40.0), Some(144)), Limit::Gpu);
    assert_eq!(limit(&at(90.0), &load(50.0, 97.0, 40.0), Some(144)), Limit::Cpu);
    assert_eq!(limit(&at(90.0), &load(50.0, 50.0, 4.0), Some(144)), Limit::Memory);
    assert_eq!(limit(&at(60.0), &load(40.0, 40.0, 40.0), Some(144)), Limit::Capped(60));
    assert_eq!(limit(&at(144.0), &load(40.0, 40.0, 40.0), Some(144)), Limit::Capped(144));
    assert_eq!(limit(&at(90.0), &load(70.0, 60.0, 40.0), Some(144)), Limit::Unclear);
    assert_eq!(limit(&at(90.0), &Load::default(), None), Limit::Unclear);
}

#[test]
fn a_small_change_is_no_measurable_difference() {
    let at = |fps: f64| stats(&vec![(1000.0 / fps) as f32; 300]).unwrap();
    assert_eq!(compare(&at(100.0), &at(103.0)), Verdict::Same);
    assert_eq!(compare(&at(100.0), &at(120.0)), Verdict::Better(20));
    assert_eq!(compare(&at(100.0), &at(80.0)), Verdict::Worse(20));
}

#[cfg(windows)]
mod registry {
    use prune_core::game_analyzer::tweaks::{Data, Journal, Tweak, apply, current, is_on, put, undo};

    struct Base(String);

    impl Base {
        fn new(name: &str) -> Base {
            Base(format!("Software\\PruneTest-{:x}-{name}\\", std::process::id()))
        }
    }

    impl Drop for Base {
        fn drop(&mut self) {
            let key = format!("HKCU\\{}", self.0.trim_end_matches('\\'));
            let _ = prune_core::removal::regexe::delete_key(&key);
        }
    }

    const EXE: &str = "X:\\Games\\Fx\\fx.exe";

    #[test]
    fn a_tweak_is_put_back_as_it_was() {
        let base = Base::new("back");
        let changes = Tweak::BackgroundRecording.changes(EXE);
        let first = &changes[0];
        put(&base.0, first, Some(&Data::Number(1))).unwrap();
        let mut journal = Journal::default();
        assert!(!is_on(&base.0, Tweak::BackgroundRecording, EXE));
        apply(&base.0, Tweak::BackgroundRecording, EXE, &mut journal).unwrap();
        assert!(is_on(&base.0, Tweak::BackgroundRecording, EXE));
        // Applying twice must not forget what was there first.
        apply(&base.0, Tweak::BackgroundRecording, EXE, &mut journal).unwrap();
        undo(&base.0, Tweak::BackgroundRecording, EXE, &mut journal).unwrap();
        assert_eq!(current(&base.0, first), Some(Data::Number(1)));
        // What was not there is taken away again.
        assert_eq!(current(&base.0, &changes[1]), None);
        assert!(!journal.applied(Tweak::BackgroundRecording, EXE));
    }

    #[test]
    fn a_games_own_flags_are_kept() {
        let base = Base::new("flags");
        let change = &Tweak::FullscreenOptimizations.changes(EXE)[0];
        put(&base.0, change, Some(&Data::Text("~ HIGHDPIAWARE".into()))).unwrap();
        let mut journal = Journal::default();
        apply(&base.0, Tweak::FullscreenOptimizations, EXE, &mut journal).unwrap();
        let text = current(&base.0, change);
        assert_eq!(text, Some(Data::Text("~ HIGHDPIAWARE DISABLEDXMAXIMIZEDWINDOWEDMODE".into())));
        undo(&base.0, Tweak::FullscreenOptimizations, EXE, &mut journal).unwrap();
        assert_eq!(current(&base.0, change), Some(Data::Text("~ HIGHDPIAWARE".into())));
    }
}
