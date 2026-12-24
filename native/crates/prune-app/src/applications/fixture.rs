//! Made-up programs for `--render-screens` and the tests, so the screen can be
//! drawn in every state without reading this machine. Nothing here is real
//! data: the names are the kind a real list holds, the numbers are invented.

use std::collections::HashMap;

use prune_core::programs::loader::Stage;
use prune_core::programs::model::{Arch, Health, Program, SigStatus, Signature, Source};
use prune_core::programs::view::date_from_day_number;

use super::Delivery;

/// What the rendered screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fixture {
    /// Not applicable: the screen keeps its real (loading) state.
    None,
    #[default]
    Loaded,
    /// The list has not arrived: the skeleton.
    Loading,
    /// The registry read failed.
    Error,
    /// The read found no programs at all: the Retry state.
    NoPrograms,
    /// A search that matches nothing.
    NothingMatches,
    /// A few rows ticked: the batch bar.
    Selected,
}

fn program(id: &str, name: &str, publisher: &str, bytes: Option<u64>, ago: Option<i64>, today: i64) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        publisher: publisher.into(),
        size_bytes: bytes,
        install_date: ago.map(|d| date_from_day_number(today - d)),
        architecture: Some(Arch::Bits64),
        install_location: Some(format!(r"C:\Program Files\{name}")),
        uninstall_string: Some(format!(r#""C:\Program Files\{name}\unins000.exe""#)),
        registry_key: Some(format!(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{id}")),
        health: Some(Health::default()),
        ..Program::default()
    }
}

const GB: u64 = 1 << 30;
const MB: u64 = 1 << 20;

pub fn programs(today: i64) -> Vec<Program> {
    let mut list = vec![
        Program {
            version: "1.4.2".into(),
            ..program("wave", "Wave Quest", "Kuro Games", Some(93 * GB), Some(3), today)
        },
        Program {
            version: "38.5.1".into(),
            ..program("frame", "Starforge", "Digital Works", Some(51 * GB), Some(320), today)
        },
        Program {
            architecture: None,
            version: "9.2".into(),
            ..program("league", "Rift Legends", "Riot Studios, Inc", Some(40 * GB), Some(2), today)
        },
        Program {
            version: "7.0.1".into(),
            ..program("steam", "Steam", "Valve Corporation", Some(14 * GB), Some(400), today)
        },
        Program {
            version: "126.0".into(),
            signature: Some(Signature { status: SigStatus::Valid, signer: Some("Brave Software".into()) }),
            ..program("brave", "Brave", "Brave Software", Some(900 * MB), Some(40), today)
        },
        Program {
            version: "23.01".into(),
            signature: Some(Signature { status: SigStatus::Unsigned, signer: None }),
            ..program("7zip", "7-Zip", "Igor Pavlov", None, None, today)
        },
        Program {
            version: "3.1".into(),
            install_date_approximate: true,
            ..program("tool", "Disk Tool", "Acme", Some(12 * MB), Some(90), today)
        },
        Program {
            install_location: None,
            ..program("noloc", "Legacy Suite", "Contoso", Some(300 * MB), Some(700), today)
        },
        Program {
            health: Some(Health { orphaned: true, ..Health::default() }),
            ..program("gone", "Removed Thing", "Nobody", Some(5 * MB), Some(500), today)
        },
        Program {
            version: "14.38.33135".into(),
            ..program(
                "vc",
                "Microsoft Visual C++ Redistributable",
                "Microsoft Corporation",
                Some(20 * MB),
                Some(200),
                today,
            )
        },
    ];
    list.push(Program {
        id: "store:Paint_11".into(),
        name: "Paint".into(),
        publisher: "Microsoft Corporation".into(),
        version: "11.2410.1.0".into(),
        source: Source::Store,
        size_bytes: Some(144 * MB),
        install_date: Some(date_from_day_number(today - 60)),
        install_date_approximate: true,
        package_full_name: Some("Paint_11".into()),
        install_location: Some(r"C:\Program Files\WindowsApps\Paint".into()),
        architecture: Some(Arch::Bits64),
        ..Program::default()
    });
    list.push(Program {
        id: "store:SecHealth".into(),
        name: "Windows Security".into(),
        publisher: "Microsoft Corporation".into(),
        source: Source::Store,
        size_bytes: Some(27 * MB),
        package_full_name: Some("SecHealth".into()),
        install_location: Some(r"C:\Program Files\WindowsApps\Sec".into()),
        ..Program::default()
    });
    list.push(Program {
        id: "chocolatey:oscdimg".into(),
        name: "Oscdimg in PATH".into(),
        version: "1.0.0".into(),
        source: Source::Chocolatey,
        chocolatey_id: Some("oscdimg".into()),
        size_bytes: Some(2 * MB),
        install_location: Some(r"C:\ProgramData\chocolatey\lib\oscdimg".into()),
        ..Program::default()
    });
    list
}

pub fn extensions() -> Vec<Program> {
    vec![Program {
        id: "extension:brave:Default:abc".into(),
        name: "uBlock Origin".into(),
        version: "1.60.0".into(),
        browser: Some("Brave".into()),
        extension_id: Some("abcdefghijklmnopabcdefghijklmnop".into()),
        source: Source::Extension,
        size_bytes: Some(20 * MB),
        install_location: Some(r"C:\Users\u\AppData\Local\Ext\abc".into()),
        enabled: Some(false),
        ..Program::default()
    }]
}

/// The answers of a finished load, in the order they might arrive.
pub fn stages(fixture: Fixture, today: i64) -> Vec<Stage> {
    let all = programs(today);
    let of = |source: Source| -> Vec<Program> { all.iter().filter(|p| p.source == source).cloned().collect() };
    match fixture {
        Fixture::None | Fixture::Loading => Vec::new(),
        Fixture::Error => vec![Stage::Failed("list", "Access is denied. (os error 5)".into())],
        // What the loader sends for an empty read: the empty list, and no failure.
        Fixture::NoPrograms => vec![Stage::List(Vec::new())],
        _ => vec![
            Stage::List(of(Source::Registry)),
            // Theirs came with the list; there is nothing more to measure.
            Stage::Sizes(HashMap::new()),
            Stage::Store(of(Source::Store)),
            Stage::NonRemovable(HashMap::from([("Paint_11".to_owned(), false), ("SecHealth".to_owned(), true)])),
            Stage::Chocolatey { rows: of(Source::Chocolatey), managed: HashMap::new() },
            Stage::Extensions(extensions()),
        ],
    }
}

pub fn deliveries(fixture: Fixture, today: i64) -> Vec<Delivery> {
    stages(fixture, today).into_iter().map(Delivery::new).collect()
}
