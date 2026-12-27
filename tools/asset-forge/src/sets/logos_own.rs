//! TJX's own logo in the logo index. Its files were supplied by hand (`assets/logos/own/`, taken
//! from TJX's film), so no job downloads, draws or sweeps them; its entry is kept in
//! `tools/asset-forge/data/logos.json` under `own`, because the index job of [`super::logos`]
//! writes `assets/logos/logos.json` anew from its own brands. This step stands beside that set
//! and not in it: every brand's fingerprint holds the text of `logos.rs`, so a change there
//! would download and draw all of them again.
use crate::ctx::{read, Ctx};
use crate::error::{ForgeError, Result};
use crate::img;
use serde_json::{Map, Value};
use std::path::Path;

/// The index the logo zone reads.
const INDEX: &str = "assets/logos/logos.json";

/// Puts TJX's own logo back into the index after the logo set was built, unless it is there, as it
/// is after a build that found every logo fresh. The index's ledger record then says what the file
/// holds, in both cases.
pub fn add(ctx: &mut Ctx) -> Result<()> {
    let own = parse(&ctx.paths.forge_dir().join("data").join("logos.json"))?["own"].take();
    let path = ctx.abs(INDEX);
    let mut index = parse(&path)?;
    let added = merge(&mut index, &own);
    let text = serde_json::to_string_pretty(&index).map_err(|source| ForgeError::Json {
        context: INDEX.into(),
        source,
    })? + "\n";
    if added {
        img::write_file(&path, text.as_bytes())?;
        println!("  > logos: TJX's own logo is in the index");
    }
    let record = ctx.ledger.records().find(|r| r.path == INDEX).cloned();
    if let Some(mut record) = record {
        record.bytes = text.len() as u64;
        record.dims = format!("{} brands", index["count"]);
        ctx.ledger.put(record);
    }
    Ok(())
}

fn parse(path: &Path) -> Result<Value> {
    serde_json::from_slice(&read(path)?).map_err(|source| ForgeError::Json {
        context: path.display().to_string(),
        source,
    })
}

/// Puts the `own` brands of the source data into the index (`logos.json`): their entries, their
/// aliases and the count. True when that changed the index.
fn merge(index: &mut Value, own: &Value) -> bool {
    let before = index.clone();
    for part in ["logos", "aliases"] {
        let into = index.get_mut(part).and_then(Value::as_object_mut);
        if let (Some(into), Some(from)) = (into, own[part].as_object()) {
            into.extend(from.clone());
        }
    }
    let count = index["logos"].as_object().map_or(0, Map::len);
    if let Some(index) = index.as_object_mut() {
        index.insert("count".into(), count.into());
    }
    *index != before
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{AssetRecord, Ledger};
    use crate::paths::Paths;
    use std::path::PathBuf;

    fn repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn json(rel: &str) -> Value {
        let text = std::fs::read_to_string(repo().join(rel)).expect("the file reads");
        serde_json::from_str(&text).expect("the file is JSON")
    }

    fn own() -> Value {
        json("tools/asset-forge/data/logos.json")["own"].clone()
    }

    #[test]
    fn the_index_gets_tjx_s_own_logo_back_when_it_is_written_anew() {
        let shipped = json("assets/logos/logos.json");
        // As the index job writes it: the downloaded and drawn brands only.
        let mut index = shipped.clone();
        let brands = index["logos"].as_object_mut().expect("the brands");
        brands.remove("TJX").expect("the shipped index has TJX's logo");
        let count = brands.len();
        index["aliases"].as_object_mut().expect("the aliases").remove("TJX");
        index["count"] = Value::from(count);

        assert!(merge(&mut index, &own()), "the entry was missing");
        assert_eq!(index, shipped, "the entry, its alias and the count");
        assert!(!merge(&mut index, &own()), "a second time changes nothing");
    }

    /// The step itself, in a folder of its own: after a build that wrote the index anew, and after
    /// one that found every logo fresh, the ledger says what the file holds.
    #[test]
    fn the_ledger_says_what_the_index_holds_whether_or_not_it_was_written_anew() {
        let root = std::env::temp_dir().join(format!("forge_logos_own_{}", std::process::id()));
        let shipped = std::fs::read_to_string(repo().join(INDEX)).expect("the index reads");
        let shipped = shipped.replace("\r\n", "\n");
        let source = "tools/asset-forge/data/logos.json";
        for dir in ["tools/asset-forge/data", "assets/logos"] {
            std::fs::create_dir_all(root.join(dir)).expect("a folder of its own");
        }
        std::fs::copy(repo().join(source), root.join(source)).expect("the source data");
        // Another brand where ours would be, as the index job leaves it.
        let without_ours = shipped.replace("\"TJX\"", "\"THEIRS\"");
        assert_ne!(without_ours, shipped);

        let paths = Paths {
            root: root.clone(),
            ..Paths::discover()
        };
        let mut ctx = Ctx::new(paths, false, None).expect("a context");
        let ledger = Ledger::load(&repo().join("assets")).expect("the ledger");
        let record = ledger.records().find(|r| r.path == INDEX).expect("the index's record");
        for index in [&without_ours, &shipped] {
            std::fs::write(root.join(INDEX), index).expect("the index");
            ctx.ledger.put(AssetRecord {
                dims: "91 brands".into(),
                bytes: 43_742,
                ..record.clone()
            });
            add(&mut ctx).expect("the step");
            let text = std::fs::read_to_string(root.join(INDEX)).expect("the index reads");
            let brands = text.matches("\"dial\":").count();
            let now = ctx.ledger.records().next().expect("its record");
            assert_eq!(
                (now.dims.clone(), now.bytes),
                (format!("{brands} brands"), text.len() as u64)
            );
        }
        std::fs::remove_dir_all(&root).expect("the folder goes again");
    }

    #[test]
    fn the_files_of_an_own_logo_are_there() {
        let own = own();
        let brands = own["logos"].as_object().expect("the own brands");
        assert!(brands.contains_key("TJX"), "{own}");
        for (key, entry) in brands {
            for file in ["dial", "full", "mono", "svg"] {
                let rel = entry[file].as_str().expect("a file name");
                assert!(
                    rel.starts_with("own/"),
                    "{key}: {rel} is outside the folder the sweep spares"
                );
                assert!(
                    repo().join("assets/logos").join(rel).is_file(),
                    "{key}: {rel} is missing"
                );
            }
        }
    }
}
