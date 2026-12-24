//! When a scheduled clean is due (3.x `lib/schedule.js`). Pure: the clock and
//! the time zone are passed in.
//!
//! Dates are walked as local calendar days and each is turned into an instant by
//! the time zone itself, so a clock change is Windows' business and never a
//! "24 hours" constant here.
use serde_json::Value;

/// A machine off for three years should say "a lot", not count a thousand.
pub const MAX_REPORTED_MISSES: u32 = 99;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Daily,
    /// 0 is Sunday.
    Weekly(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    pub frequency: Frequency,
    pub hour: u8,
    pub minute: u8,
}

fn whole(value: &Value, most: u8) -> Option<u8> {
    let n = value.as_f64()?;
    (n.fract() == 0.0 && n >= 0.0 && n <= f64::from(most)).then_some(n as u8)
}

/// The schedule the saved `automation` setting describes, or `None` when it is
/// off or says something that is not a time. A broken file must never produce a
/// schedule that runs at a time nobody chose.
pub fn schedule_of(automation: Option<&Value>) -> Option<Schedule> {
    let a = automation?;
    if a["enabled"] != true {
        return None;
    }
    let frequency = match a["frequency"].as_str()? {
        "daily" => Frequency::Daily,
        "weekly" => Frequency::Weekly(whole(&a["weekday"], 6)?),
        _ => return None,
    };
    Some(Schedule { frequency, hour: whole(&a["hour"], 23)?, minute: whole(&a["minute"], 59)? })
}

/// A local date and time, to the minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Civil {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

impl Civil {
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Civil {
        Civil { year, month, day, hour, minute }
    }

    /// Days since 1970-01-01.
    pub fn days(&self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let month = i64::from(self.month);
        let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }

    pub fn from_days(days: i64, hour: u32, minute: u32) -> Civil {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Civil { year, month, day, hour, minute }
    }

    /// This date and time read as if it were UTC.
    pub fn naive_ms(&self) -> i64 {
        (self.days() * 1440 + i64::from(self.hour) * 60 + i64::from(self.minute)) * 60_000
    }

    pub fn from_naive_ms(ms: i64) -> Civil {
        let minutes = ms.div_euclid(60_000);
        let of_day = minutes.rem_euclid(1440) as u32;
        Civil::from_days(minutes.div_euclid(1440), of_day / 60, of_day % 60)
    }
}

/// 0 is Sunday; 1970-01-01 was a Thursday.
fn weekday(days: i64) -> u8 {
    (days + 4).rem_euclid(7) as u8
}

/// Local time, both ways. Instants are milliseconds since 1970, UTC.
pub trait Zone: Send + Sync {
    fn civil(&self, utc_ms: i64) -> Civil;
    fn utc_ms(&self, civil: Civil) -> i64;
}

/// A zone that never changes its offset.
pub struct FixedZone {
    pub offset_minutes: i64,
}

impl Zone for FixedZone {
    fn civil(&self, utc_ms: i64) -> Civil {
        Civil::from_naive_ms(utc_ms + self.offset_minutes * 60_000)
    }
    fn utc_ms(&self, civil: Civil) -> i64 {
        civil.naive_ms() - self.offset_minutes * 60_000
    }
}

/// This PC's time zone, with its rules for the date in question.
pub struct LocalZone;

#[cfg(windows)]
impl Zone for LocalZone {
    fn civil(&self, utc_ms: i64) -> Civil {
        use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
        let utc = to_system(Civil::from_naive_ms(utc_ms));
        let mut local = Default::default();
        // SAFETY: both are valid SYSTEMTIMEs.
        match unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut local) } {
            Ok(()) => from_system(&local),
            Err(_) => Civil::from_naive_ms(utc_ms),
        }
    }
    fn utc_ms(&self, civil: Civil) -> i64 {
        use windows::Win32::System::Time::TzSpecificLocalTimeToSystemTime;
        let local = to_system(civil);
        let mut utc = Default::default();
        // SAFETY: both are valid SYSTEMTIMEs.
        match unsafe { TzSpecificLocalTimeToSystemTime(None, &local, &mut utc) } {
            Ok(()) => from_system(&utc).naive_ms(),
            Err(_) => civil.naive_ms(),
        }
    }
}

#[cfg(windows)]
fn to_system(c: Civil) -> windows::Win32::Foundation::SYSTEMTIME {
    windows::Win32::Foundation::SYSTEMTIME {
        wYear: c.year as u16,
        wMonth: c.month as u16,
        wDay: c.day as u16,
        wHour: c.hour as u16,
        wMinute: c.minute as u16,
        ..Default::default()
    }
}

#[cfg(windows)]
fn from_system(s: &windows::Win32::Foundation::SYSTEMTIME) -> Civil {
    Civil::new(s.wYear.into(), s.wMonth.into(), s.wDay.into(), s.wHour.into(), s.wMinute.into())
}

#[cfg(not(windows))]
impl Zone for LocalZone {
    fn civil(&self, utc_ms: i64) -> Civil {
        Civil::from_naive_ms(utc_ms)
    }
    fn utc_ms(&self, civil: Civil) -> i64 {
        civil.naive_ms()
    }
}

/// The scheduled instant on the day `step` away from `from`'s, walking on until
/// it is on the right side of `from` and on the right weekday.
fn walk(schedule: &Schedule, from: i64, step: i64, zone: &dyn Zone) -> i64 {
    let at = |days: i64| zone.utc_ms(Civil::from_days(days, schedule.hour.into(), schedule.minute.into()));
    let mut days = zone.civil(from).days();
    // The exact minute counts as run, not due again, or a run that finishes at
    // that instant would be next as well and fire for ever.
    if (step > 0 && at(days) <= from) || (step < 0 && at(days) >= from) {
        days += step;
    }
    if let Frequency::Weekly(wanted) = schedule.frequency {
        while weekday(days) != wanted % 7 {
            days += step;
        }
    }
    at(days)
}

pub fn next_run(schedule: &Schedule, from: i64, zone: &dyn Zone) -> i64 {
    walk(schedule, from, 1, zone)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Due {
    pub due: bool,
    pub missed: u32,
    pub next_run: Option<i64>,
}

/// Whether a run is owed now, and how many windows went by unrun before it.
pub fn due_run(schedule: Option<&Schedule>, last_run: Option<i64>, now: i64, zone: &dyn Zone) -> Due {
    let Some(schedule) = schedule else { return Due::default() };
    let idle = Due { due: false, missed: 0, next_run: Some(next_run(schedule, now, zone)) };
    // A clock that moved backwards.
    if last_run.is_some_and(|last| last > now) {
        return idle;
    }
    let previous = walk(schedule, now, -1, zone);
    let Some(last) = last_run else {
        // Never run: today's window, if it has passed, and nothing older.
        let midnight = zone.utc_ms(Civil::from_days(zone.civil(now).days(), 0, 0));
        return Due { due: previous >= midnight, ..idle };
    };
    if last >= previous {
        return idle;
    }
    let mut missed = 0;
    let mut cursor = previous;
    while missed < MAX_REPORTED_MISSES {
        let earlier = walk(schedule, cursor, -1, zone);
        if earlier <= last {
            break;
        }
        missed += 1;
        cursor = earlier;
    }
    Due { due: true, missed, ..idle }
}
