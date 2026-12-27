//! The Phase 2b dialogs drawn to PNG for the owner's check: every step of the
//! uninstall dialog, the batch dialog, the Store and source removals, and the
//! Undo toast. Each is driven through its own `update` with made-up answers
//! (a scan result, a removal outcome), never by running anything.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use prune_core::leftovers::model::{Confidence, FileItem, Group, RegistryItem, ScanMode, ScanResult, TaskItem};
use prune_core::programs::model::{Health, Program, SigStatus, Signature, Source};
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{Counts, Destination, FailedFile, MovedFile, RegistryTarget, TaskRef};
use prune_core::removal::tasks::{TaskFailure, TaskRemoval};
use prune_core::settings::{Settings, ThemeChoice};
use prune_core::uninstall::model::{RestorePointResult, UninstallEvent};
use prune_core::uninstall::options::from_settings;
use prune_core::uninstall::sources::SourceOutcome;
use prune_core::uninstall::wizard::{Handover, WizardEvent};
use serde_json::json;

use crate::app::{App, Startup};
use crate::modal::Modal;
use crate::render::{Image, Options, draw, write_png};
use crate::uninstall::batch::{self, Batch};
use crate::uninstall::dialog::{self, Uninstall};
use crate::uninstall::source::{self, SourceRemove};

/// One state worth seeing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Confirm,
    ConfirmBroken,
    ConfirmRunning,
    Uninstalling,
    Stalled,
    StillInstalled,
    ReadyToScan,
    Scanning,
    Review,
    Removing,
    DoneQuarantine,
    DoneRecycle,
    DonePermanent,
    BatchConfirm,
    BatchRunning,
    BatchReview,
    BatchDone,
    StoreRemove,
    FeatureConsent,
    ForcedEmpty,
    ForcedFilled,
    HunterIntro,
    HunterHunting,
    HunterPicked,
    HunterConfirmEnd,
    HunterNotInstalled,
    HunterUnreadable,
    MonitorIdle,
    MonitorRunning,
    MonitorDone,
    FindLooking,
    FindUnmatched,
    FindWindows,
    UndoToast,
    ModeQuestion,
    StartupPicks,
}

pub const SHOTS: [Shot; 36] = [
    Shot::Confirm,
    Shot::ConfirmBroken,
    Shot::ConfirmRunning,
    Shot::Uninstalling,
    Shot::Stalled,
    Shot::StillInstalled,
    Shot::ReadyToScan,
    Shot::Scanning,
    Shot::Review,
    Shot::Removing,
    Shot::DoneQuarantine,
    Shot::DoneRecycle,
    Shot::DonePermanent,
    Shot::BatchConfirm,
    Shot::BatchRunning,
    Shot::BatchReview,
    Shot::BatchDone,
    Shot::StoreRemove,
    Shot::FeatureConsent,
    Shot::ForcedEmpty,
    Shot::ForcedFilled,
    Shot::HunterIntro,
    Shot::HunterHunting,
    Shot::HunterPicked,
    Shot::HunterConfirmEnd,
    Shot::HunterNotInstalled,
    Shot::HunterUnreadable,
    Shot::MonitorIdle,
    Shot::MonitorRunning,
    Shot::MonitorDone,
    Shot::FindLooking,
    Shot::FindUnmatched,
    Shot::FindWindows,
    Shot::UndoToast,
    Shot::ModeQuestion,
    Shot::StartupPicks,
];

pub fn shot_name(s: Shot) -> &'static str {
    match s {
        Shot::Confirm => "uninstall-confirm",
        Shot::ConfirmBroken => "uninstall-confirm-broken",
        Shot::ConfirmRunning => "uninstall-confirm-running",
        Shot::Uninstalling => "uninstall-running-wizard",
        Shot::Stalled => "uninstall-stalled",
        Shot::StillInstalled => "uninstall-still-installed",
        Shot::ReadyToScan => "uninstall-ready-to-scan",
        Shot::Scanning => "uninstall-scanning",
        Shot::Review => "uninstall-review",
        Shot::Removing => "uninstall-removing",
        Shot::DoneQuarantine => "uninstall-done-quarantine",
        Shot::DoneRecycle => "uninstall-done-recycle",
        Shot::DonePermanent => "uninstall-done-permanent",
        Shot::BatchConfirm => "batch-confirm",
        Shot::BatchRunning => "batch-running",
        Shot::BatchReview => "batch-review",
        Shot::BatchDone => "batch-done",
        Shot::StoreRemove => "store-remove",
        Shot::FeatureConsent => "feature-consent",
        Shot::ForcedEmpty => "forced-empty",
        Shot::ForcedFilled => "forced-filled",
        Shot::HunterIntro => "hunter-intro",
        Shot::HunterHunting => "hunter-hunting",
        Shot::HunterPicked => "hunter-picked",
        Shot::HunterConfirmEnd => "hunter-confirm-end",
        Shot::HunterNotInstalled => "hunter-not-installed",
        Shot::HunterUnreadable => "hunter-unreadable",
        Shot::MonitorIdle => "monitor-idle",
        Shot::MonitorRunning => "monitor-running",
        Shot::MonitorDone => "monitor-done",
        Shot::FindLooking => "find-looking",
        Shot::FindUnmatched => "find-unmatched",
        Shot::FindWindows => "find-windows",
        Shot::UndoToast => "undo-toast",
        Shot::ModeQuestion => "mode-question",
        Shot::StartupPicks => "startup-picks",
    }
}

const G: u64 = 1;

fn program() -> Program {
    Program {
        id: "steam".into(),
        name: "Steam".into(),
        publisher: "Valve Corporation".into(),
        version: "7.0.1".into(),
        size_bytes: Some(14 * 1024 * 1024 * 1024),
        uninstall_string: Some(r#""C:\Program Files (x86)\Steam\uninstall.exe""#.into()),
        install_location: Some(r"C:\Program Files (x86)\Steam".into()),
        signature: Some(Signature { status: SigStatus::Valid, signer: Some("Valve Corporation".into()) }),
        ..Program::default()
    }
}

fn scan() -> ScanResult {
    let file = |path: &str, c: Confidence, size: u64| FileItem {
        path: path.into(),
        confidence: Some(c),
        size_bytes: size,
        ..FileItem::default()
    };
    let mut files = Group::of(vec![
        file(r"C:\Program Files (x86)\Steam", Confidence::Certain, 2_400_000_000),
        file(
            r"C:\Users\Alex\AppData\Local\Steam\htmlcache\Default\Service Worker\CacheStorage\a1b2c3d4e5f6\index-dir",
            Confidence::Likely,
            96_000_000,
        ),
        file(r"C:\Users\Alex\AppData\Roaming\Steam", Confidence::Likely, 1_200_000),
        file(r"C:\ProgramData\Valve", Confidence::Possible, 4_096),
    ]);
    files.excluded = Some(2);
    files.protected = Some(1);
    let key = |path: &str, value: Option<&str>, c: Confidence| RegistryItem {
        path: path.into(),
        value_name: value.map(Into::into),
        confidence: Some(c),
        ..RegistryItem::default()
    };
    let mut registry_keys = Group::of(vec![
        key(r"HKCU\Software\Valve\Steam", None, Confidence::Certain),
        key(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", Some("Steam"), Confidence::Likely),
        key(r"HKLM\Software\WOW6432Node\Valve", None, Confidence::Possible),
    ]);
    registry_keys.excluded = Some(1);
    let mut tasks = Group::of(vec![TaskItem {
        name: "SteamUpdate".into(),
        path: r"\".into(),
        confidence: Some(Confidence::Likely),
        ..TaskItem::default()
    }]);
    tasks.ok = false;
    ScanResult { files, registry_keys, scheduled_tasks: tasks, ..ScanResult::default() }
}

fn outcome(destination: Destination, failures: bool) -> RemovalOutcome {
    let moved = |path: &str, size: u64, dir: bool| MovedFile {
        original_path: path.into(),
        size_bytes: size,
        is_directory: dir,
        file_count: Some(if dir { 1240 } else { 1 }),
        ..MovedFile::default()
    };
    RemovalOutcome {
        program_name: "Steam".into(),
        created_at: Some(1),
        batch_dir: (destination == Destination::Quarantine)
            .then(|| r"C:\Users\Alex\AppData\Roaming\Prune\quarantine\1-Steam".into()),
        files: vec![
            moved(r"C:\Program Files (x86)\Steam", 2_400_000_000, true),
            moved(r"C:\Users\Alex\AppData\Roaming\Steam", 1_200_000, true),
        ],
        failed_files: if failures {
            vec![FailedFile {
                path: r"C:\Users\Alex\AppData\Local\Steam\htmlcache\data_1".into(),
                reason: "The process cannot access the file because it is being used by another process.".into(),
            }]
        } else {
            vec![]
        },
        scheduled_for_reboot: vec![],
        registry_keys: vec![
            RegistryTarget::Key(r"HKCU\Software\Valve\Steam".into()),
            RegistryTarget::Value {
                path: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run".into(),
                value_name: "Steam".into(),
            },
        ],
        failed_registry_keys: if failures {
            vec![RegistryTarget::Key(r"HKLM\Software\WOW6432Node\Valve".into())]
        } else {
            vec![]
        },
        reg_files: vec![],
        total_size_bytes: 2_401_200_000,
        counts: Counts { folder_count: 2, file_count: 1483, registry_key_count: 1, registry_value_count: 1 },
        destination,
        scheduled_tasks: Some(TaskRemoval {
            removed: vec![TaskRef { name: "SteamUpdate".into(), path: r"\".into() }],
            failed: if failures {
                vec![TaskFailure {
                    name: "SteamHelper".into(),
                    path: r"\Valve\".into(),
                    reason: "Access is denied.".into(),
                    cancelled: false,
                }]
            } else {
                vec![]
            },
            backup_dir: None,
            elevated: false,
        }),
        restore_point: RestorePointResult {
            created: !failures,
            reason: failures.then(|| "System Protection is turned off".into()),
        },
        limits: Default::default(),
    }
}

fn settings_for(o: &Options, destination: &str) -> Settings {
    let mut s = Settings::default();
    s.theme = if o.theme == ThemeChoice::Light { ThemeChoice::Light } else { ThemeChoice::Dark };
    s.theme_synced = true;
    s.language = o.lang.clone();
    s.set_rest("leftoverDestination", json!(destination));
    s.set_rest("preselectLeftovers", json!(true));
    s
}

fn single(shot: Shot, settings: &Settings) -> Uninstall {
    use dialog::Msg;
    let opts = from_settings(settings);
    let p = program();
    let mut d = match shot {
        Shot::ConfirmBroken => {
            let health = Health {
                orphaned: true,
                reason: Some("The uninstaller this program registered is missing.".into()),
                ..Health::default()
            };
            Uninstall::new(Program { health: Some(health), ..p }, false, opts, None, G)
        }
        Shot::ConfirmRunning => Uninstall::new(p, true, opts, None, G),
        _ => Uninstall::new(p, false, opts, None, G),
    };
    if matches!(shot, Shot::Confirm | Shot::ConfirmBroken | Shot::ConfirmRunning) {
        return d;
    }
    d.update(Msg::Start);
    match shot {
        Shot::Uninstalling => {
            d.update(Msg::Event(
                G,
                UninstallEvent::Wizard(WizardEvent::Answered {
                    act: "invoke".into(),
                    label: "Next".into(),
                    window: "Steam Uninstall".into(),
                }),
            ));
            return d;
        }
        Shot::Stalled => {
            d.update(Msg::Event(
                G,
                UninstallEvent::Wizard(WizardEvent::Handover {
                    reason: Handover::Personal,
                    window: "Steam Uninstall".into(),
                }),
            ));
            d.update(Msg::Stall(G));
            return d;
        }
        Shot::StillInstalled => {
            d.update(Msg::Event(G, UninstallEvent::Done { code: Some(0), still_installed: Some(true) }));
        }
        _ => {}
    }
    d.update(Msg::ChooseScanMode(ScanMode::Moderate));
    d.update(Msg::Uninstalled(G, Ok(())));
    if shot == Shot::StillInstalled {
        return d;
    }
    if shot == Shot::ReadyToScan {
        d.update(Msg::Scanned(G, Err("The scan could not start.".into())));
        return d;
    }
    if shot == Shot::Scanning {
        return d;
    }
    d.update(Msg::Scanned(G, Ok(Box::new(scan()))));
    if shot == Shot::Review {
        return d;
    }
    d.update(Msg::Confirm);
    if shot == Shot::Removing {
        return d;
    }
    let destination = d.destination();
    d.update(Msg::Removed(G, Ok(Box::new(outcome(destination, shot == Shot::DonePermanent)))));
    d
}

fn batch_programs() -> Vec<Program> {
    let p = |id: &str, name: &str, uninstall: &str, size: u64| Program {
        id: id.into(),
        name: name.into(),
        publisher: "Valve Corporation".into(),
        uninstall_string: Some(uninstall.into()),
        size_bytes: Some(size),
        ..Program::default()
    };
    vec![
        program(),
        p(
            "wf",
            "Starforge",
            r#""C:\Program Files (x86)\Steam\steam.exe" steam://uninstall/230410"#,
            51 * 1024 * 1024 * 1024,
        ),
        p("7zip", "7-Zip", r#""C:\Program Files\7-Zip\Uninstall.exe""#, 6_000_000),
        Program {
            id: "store:Paint_11".into(),
            name: "Paint".into(),
            publisher: "Microsoft Corporation".into(),
            source: Source::Store,
            package_full_name: Some("Microsoft.Paint_11.2410.28.0_x64__8wekyb3d8bbwe".into()),
            ..Program::default()
        },
    ]
}

fn batch_dialog(shot: Shot, settings: &Settings, label: String) -> Batch {
    use batch::Msg;
    let mut b = Batch::new(&batch_programs(), from_settings(settings), label, G);
    if shot == Shot::BatchConfirm {
        return b;
    }
    b.update(Msg::Start);
    let first = b.programs[0].id.clone();
    if shot == Shot::BatchRunning {
        b.update(Msg::ProgramDone(G, first, Ok(())));
        return b;
    }
    let ids: Vec<String> = b.programs.iter().map(|p| p.id.clone()).collect();
    for (i, id) in ids.into_iter().enumerate() {
        let result = if i == 2 { Err("The uninstaller exited with code 1603.".to_owned()) } else { Ok(()) };
        b.update(Msg::ProgramDone(G, id, result));
    }
    b.update(Msg::Scan);
    let scans = vec![("Steam".to_owned(), scan()), ("Starforge".to_owned(), ScanResult::default())];
    b.update(Msg::Scanned(G, Ok(scans)));
    if shot == Shot::BatchReview {
        return b;
    }
    b.update(Msg::Confirm);
    b.update(Msg::Removed(G, Ok(Box::new(outcome(Destination::Quarantine, false)))));
    b
}

/// The app with this state shown over the Applications screen.
pub fn dialog_app(shot: Shot, o: &Options) -> App {
    let destination = match shot {
        Shot::DoneRecycle => "recycle",
        Shot::DonePermanent => "permanent",
        _ => "quarantine",
    };
    let settings = settings_for(o, destination);
    let mut app = App::new(Startup { settings: settings.clone(), reduced_motion: true, ..Startup::default() });
    let _ = app.update(crate::app::Message::Navigate(crate::screen::Screen::Applications));
    app.load_applications_fixture(o.applications);
    let modal = match shot {
        Shot::BatchConfirm | Shot::BatchRunning | Shot::BatchReview | Shot::BatchDone => {
            let label = app.catalog().t("batchUninstallModal.historyLabel", &[("n", prune_core::i18n::count(4))]);
            Some(Modal::Batch(Box::new(batch_dialog(shot, &settings, label))))
        }
        Shot::StoreRemove => {
            let store = batch_programs().pop().unwrap();
            Some(Modal::Source(Box::new(SourceRemove::new(store, G))))
        }
        Shot::FeatureConsent => {
            let feature = Program {
                id: "feature:Microsoft-Windows-Subsystem-Linux".into(),
                name: "Windows Subsystem for Linux".into(),
                publisher: "Microsoft".into(),
                source: Source::Feature,
                feature_name: Some("Microsoft-Windows-Subsystem-Linux".into()),
                ..Program::default()
            };
            let mut s = SourceRemove::new(feature, G);
            s.update(source::Msg::Confirm);
            let consent = SourceOutcome {
                needs_consent: true,
                reason: Some("System Protection is turned off for drive C:.".into()),
                ..SourceOutcome::default()
            };
            s.update(source::Msg::Removed(G, consent));
            Some(Modal::Source(Box::new(s)))
        }
        Shot::ForcedEmpty => Some(Modal::Forced(Box::new(crate::uninstall::forced::Forced::new("", "", G)))),
        Shot::ForcedFilled => Some(Modal::Forced(Box::new(crate::uninstall::forced::Forced::new(
            "Old Game Launcher",
            r"D:\Games\Old Game Launcher",
            G,
        )))),
        Shot::HunterIntro
        | Shot::HunterHunting
        | Shot::HunterPicked
        | Shot::HunterConfirmEnd
        | Shot::HunterNotInstalled
        | Shot::HunterUnreadable => Some(Modal::Hunter(Box::new(hunter_dialog(shot)))),
        Shot::MonitorIdle | Shot::MonitorRunning | Shot::MonitorDone => {
            Some(Modal::Monitor(Box::new(monitor_dialog(shot))))
        }
        Shot::FindLooking | Shot::FindUnmatched | Shot::FindWindows => {
            use crate::uninstall::find::{Find, Msg, Outcome};
            let mut d = Find::new(r"D:\Games\Old Game Launcher\Launcher.exe", G);
            match shot {
                Shot::FindUnmatched => {
                    d.update(Msg::Found(
                        G,
                        Outcome::Unmatched { name: "Launcher".into(), folder: r"D:\Games\Old Game Launcher".into() },
                    ));
                }
                Shot::FindWindows => {
                    d.path = r"C:\Windows\System32\notepad.exe".into();
                    d.update(Msg::Found(G, Outcome::Windows));
                }
                _ => {}
            }
            Some(Modal::Find(Box::new(d)))
        }
        Shot::UndoToast => None,
        Shot::ModeQuestion => {
            let picked = prune_core::interface::Mode::Full;
            Some(Modal::ModeChoice(crate::mode_choice::ModeChoice { picked, auto: true }))
        }
        Shot::StartupPicks => {
            use crate::startup::picks::{Line, Picks};
            use prune_core::startup::recommended::Why;
            let made = [("Discord", Why::Chat), ("Steam", Why::Games), ("Spotify", Why::Music)];
            let line =
                |(name, why): (&str, Why)| Line { id: name.into(), name: name.into(), why, ticked: name != "Spotify" };
            Some(Modal::StartupPicks(Picks { lines: made.map(line).to_vec() }))
        }
        other => Some(Modal::Uninstall(Box::new(single(other, &settings)))),
    };
    if let Some(m) = modal {
        app.show_modal(m);
    }
    if shot == Shot::UndoToast {
        app.show_undo_toast_for_render("Steam", PathBuf::from(r"C:\q\1-Steam"));
    }
    app
}

pub fn file_name(shot: Shot, o: &Options) -> String {
    format!("{}-{}-{}.png", shot_name(shot), if o.theme == ThemeChoice::Light { "light" } else { "dark" }, o.lang)
}

pub fn render_shot(shot: Shot, o: &Options) -> Image {
    draw(&dialog_app(shot, o), o)
}

pub fn render_dialogs(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    SHOTS
        .iter()
        .filter(|&&s| crate::render::wanted(o, &file_name(s, o)))
        .map(|&s| {
            let path = dir.join(file_name(s, o));
            write_png(&path, &render_shot(s, o))?;
            Ok(path)
        })
        .collect()
}

/// Which shots draw anything over the page (the toast is the only one
/// without a dialog).
pub fn has_dialog(s: Shot) -> bool {
    s != Shot::UndoToast
}

/// The order the shots appear in, for a contact sheet.
pub fn index() -> BTreeMap<usize, &'static str> {
    SHOTS.iter().enumerate().map(|(i, s)| (i, shot_name(*s))).collect()
}

/// A Hunter dialog at the state the shot names, driven through its own
/// `update`: a hunt, a drop, and the answer.
fn hunter_dialog(shot: Shot) -> crate::uninstall::hunter::Hunter {
    use crate::uninstall::hunter::{Found, Hunter, Msg, Outcome, Owner};
    use prune_core::programs::hunter::StartupEntry;
    let mut h = Hunter::new(G);
    h.elevated = false;
    if shot == Shot::HunterIntro {
        return h;
    }
    h.update(Msg::Start);
    if shot == Shot::HunterHunting {
        return h;
    }
    let found = |owner: bool| Found {
        pid: 4242,
        exe_path: r"C:\Program Files (x86)\Steam\steam.exe".into(),
        name: Some("steam.exe".into()),
        title: "Steam".into(),
        owner: owner.then(|| Owner {
            id: "steam".into(),
            name: "Steam".into(),
            install_location: Some(r"C:\Program Files (x86)\Steam".into()),
        }),
        is_prune: false,
        end_refusal: None,
        startup: vec![StartupEntry {
            id: "run:steam".into(),
            name: "Steam".into(),
            executable: Some(r"C:\Program Files (x86)\Steam\steam.exe".into()),
            enabled: owner,
        }],
    };
    let outcome = match shot {
        Shot::HunterUnreadable => Outcome::Unreadable,
        Shot::HunterNotInstalled => Outcome::Picked(Box::new(found(false))),
        _ => Outcome::Picked(Box::new(found(true))),
    };
    h.update(Msg::Looked(1, outcome));
    if shot == Shot::HunterConfirmEnd {
        h.update(Msg::AskEnd);
    }
    h
}

/// The install monitor at the state the shot names: idle with recorded
/// installs, an installer running, or a finished record.
fn monitor_dialog(shot: Shot) -> crate::uninstall::monitor::MonitorDialog {
    use crate::uninstall::monitor::{Installed, MonitorDialog, Msg};
    use prune_core::monitor::session::{State, Status, TraceInfo};
    use prune_core::monitor::traces::Summary;
    let trace = |id: &str, name: Option<&str>, key: Option<&str>, files, keys| Summary {
        id: id.into(),
        created_at: 1,
        installer: r"C:\dl\setup.exe".into(),
        program_name: name.map(str::to_owned),
        publisher: None,
        version: None,
        registry_key: key.map(str::to_owned),
        also_installed: vec![],
        file_count: files,
        registry_count: keys,
        task_count: 0,
        service_count: 0,
        partial: false,
        imported_at: None,
    };
    let programs = vec![Installed { name: "Steam".into(), registry_key: Some(r"HKLM:\SOFTWARE\U\Steam".into()) }];
    let (mut d, _) = MonitorDialog::new(programs, "2026-12-20".into(), G);
    d.update(Msg::Traces(
        G,
        vec![
            trace("aaaaaaaaaaaaaaaa", Some("Steam"), Some(r"HKLM:\SOFTWARE\U\Steam"), 412, 38),
            trace("bbbbbbbbbbbbbbbb", Some("Acme Studio"), Some(r"HKLM:\SOFTWARE\U\Acme"), 96, 11),
            trace("cccccccccccccccc", None, None, 7, 0),
        ],
    ));
    let status = |state, trace| Status {
        state: Some(state),
        installer_path: Some(r"C:\Users\Pat\Downloads\AcmeStudio_setup.exe".into()),
        started_at: Some(1),
        trace,
        ..Status::default()
    };
    match shot {
        Shot::MonitorRunning => {
            d.update(Msg::Polled(G, status(State::Installing, None)));
        }
        Shot::MonitorDone => {
            let info = TraceInfo {
                id: "bbbbbbbbbbbbbbbb".into(),
                program_name: Some("Acme Studio".into()),
                file_count: 96,
                registry_count: 11,
                task_count: 1,
                service_count: 0,
                partial: true,
            };
            d.update(Msg::Polled(G, status(State::Done, Some(info))));
        }
        _ => {}
    }
    d
}
