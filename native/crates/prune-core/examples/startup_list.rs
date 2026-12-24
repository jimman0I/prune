//! The Startup list of this PC as JSON, to compare with 3.x's. Reads only.
use prune_core::startup::read;

fn main() {
    let start = std::time::Instant::now();
    let items = read::list();
    let took = start.elapsed();
    let rows: Vec<_> = items
        .iter()
        .map(|i| {
            serde_json::json!({ "id": i.id, "name": i.name, "command": i.command, "executable": i.executable,
                "exists": i.exists, "enabled": i.enabled, "toggleNote": i.note, "description": i.description,
                "publisher": i.publisher, "running": i.running })
        })
        .collect();
    println!("{}", serde_json::Value::from(rows));
    let icons = prune_core::startup::icons::load(&items).len();
    eprintln!("{} entries in {took:?}, {icons} pictures", items.len());
}
