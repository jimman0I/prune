//! Startup entries a person may miss once they are off: they can be switched like
//! any other, but the list says what they are for and asks first. Known by their
//! program alone: a warning too many does no harm.
use super::model::Item;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Careful {
    /// Windows Security and Defender.
    Security,
    /// Came with a driver.
    Driver,
    /// Typing, languages and the on-screen keyboard.
    Input,
}

const KNOWN: [(&str, Careful); 5] = [
    ("securityhealthsystray.exe", Careful::Security),
    ("msmpeng.exe", Careful::Security),
    ("mpdefendercoreservice.exe", Careful::Security),
    ("nissrv.exe", Careful::Security),
    ("ctfmon.exe", Careful::Input),
];

/// Where Windows unpacks drivers, with the programs they bring.
const DRIVERS: &str = r"\driverstore\filerepository\";

pub fn careful(item: &Item) -> Option<Careful> {
    let path = item.executable.as_deref()?.to_lowercase().replace('/', r"\");
    let leaf = path.rsplit('\\').next()?;
    let known = KNOWN.iter().find(|(file, _)| *file == leaf).map(|(_, why)| *why);
    known.or_else(|| path.contains(DRIVERS).then_some(Careful::Driver))
}
