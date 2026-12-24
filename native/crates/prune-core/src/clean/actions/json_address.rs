//! A slash-separated address into a parsed JSON file (3.x
//! `cleanerActions/jsonAddress.js`).
//!
//! `dns_prefetching/host_referral_list` names one key two levels down. It is
//! purpose-built for that one shape, not a general path utility: addresses are
//! always a plain `/`-joined list of plain keys, never an array index or a key
//! holding a literal `/`. So only **objects** are walked (an array is not, which
//! also means no `length` or index segment resolves), and only a key the object
//! really has counts: 3.x's JavaScript reads inherited names (`constructor`,
//! `toString`) off any object as present.
use serde_json::Value;

/// The object that directly holds the addressed key, and the key's own name.
fn locate<'a>(value: &'a Value, address: &'a str) -> Option<(&'a serde_json::Map<String, Value>, &'a str)> {
    let segments: Vec<&str> = address.split('/').collect();
    let (last, parents) = segments.split_last()?;
    let mut current = value;
    for segment in parents {
        current = current.as_object()?.get(*segment)?;
    }
    let parent = current.as_object()?;
    // A key set to `null` is present; one that is absent is not.
    parent.contains_key(*last).then_some((parent, *last))
}

/// Whether the address genuinely resolves: every segment but the last is an
/// object that has it, and the last key exists.
pub fn contains(value: &Value, address: &str) -> bool {
    locate(value, address).is_some()
}

/// Deletes the addressed key and nothing else, keeping the order of what is
/// left. `false` when it was not there.
pub fn remove(value: &mut Value, address: &str) -> bool {
    if !contains(value, address) {
        return false;
    }
    let segments: Vec<&str> = address.split('/').collect();
    let Some((last, parents)) = segments.split_last() else { return false };
    let mut current = value;
    for segment in parents {
        let Some(next) = current.as_object_mut().and_then(|o| o.get_mut(*segment)) else { return false };
        current = next;
    }
    current.as_object_mut().is_some_and(|o| o.shift_remove(*last).is_some())
}
