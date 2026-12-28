//! Writes `docs/reference.md`: `cargo reference`.

use std::path::Path;

use carnage_bot::reference::reference;

fn main() -> std::io::Result<()> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference.md");
    std::fs::write(file, reference())
}
