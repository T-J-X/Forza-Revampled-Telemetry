//! Works out which dashes have shipped, by CATALOG.md's Done rule, when the crate is built: a
//! folder `src/clusters/<snake_name>/` that holds both `RESEARCH.md` and `HANDOVER.md`, and whose
//! `mod.rs` does not contain `Scaffold::new`. The list goes to `$OUT_DIR/shipped.rs`, which
//! `catalog` includes, so a dash joins the OSD carousel when it merges, with no list to keep.
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR")?).join("src").join("clusters");
    // A directory: cargo rescans everything under it, so a new HANDOVER.md, or a scaffold replaced
    // by the real dash, rebuilds the list.
    println!("cargo::rerun-if-changed={}", root.display());
    let mut shipped = Vec::new();
    for dir in fs::read_dir(&root)? {
        let dir = dir?.path();
        if !dir.is_dir() || !dir.join("RESEARCH.md").is_file() || !dir.join("HANDOVER.md").is_file() {
            continue;
        }
        let Ok(module) = fs::read_to_string(dir.join("mod.rs")) else {
            continue;
        };
        if module.contains("Scaffold::new") {
            continue;
        }
        if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
            shipped.push(name.to_owned());
        }
    }
    shipped.sort();
    let mut out = String::from(
        "/// The module names of the shipped dashes (CATALOG.md's Done rule, worked out by\n\
         /// `build.rs` when the crate was built), sorted.\n\
         const SHIPPED_SNAKES: &[&str] = &[\n",
    );
    for name in &shipped {
        writeln!(out, "    {name:?},")?;
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR")?).join("shipped.rs"), out)?;
    Ok(())
}
