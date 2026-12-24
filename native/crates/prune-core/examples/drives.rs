//! What this PC's drives say and which Windows tools it has, as JSON, to hold
//! against 3.x's answers. Reads only.
use prune_core::{health, low_disk, windows_tools};

fn main() {
    let at = std::time::Instant::now();
    let disks = health::read();
    let took = at.elapsed().as_millis() as u64;
    let tools: Vec<&str> = windows_tools::list().iter().map(|t| t.id).collect();
    let low: Vec<String> = low_disk::find(15).into_iter().map(|d| format!("{} {}%", d.drive, d.percent_free)).collect();
    let all = serde_json::json!({ "disks": disks, "ms": took, "tools": tools, "low at 15%": low });
    println!("{}", serde_json::to_string_pretty(&all).unwrap());
}
