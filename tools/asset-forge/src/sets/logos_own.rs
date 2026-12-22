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

/// Puts TJX's own logo back into the index after the logo set was built, and brings the index's
/// ledger record up to date. Does nothing when the index has it, as it has after a build that
/// found every logo fresh.
pub fn add(ctx: &mut Ctx) -> Result<()> {
    let own = parse(&ctx.paths.forge_dir().join("data").join("logos.json"))?["own"].take();
    let path = ctx.abs(INDEX);
    let mut index = parse(&path)?;
    if !merge(&mut index, &own) {
        return Ok(());
    }
    let text = serde_json::to_string_pretty(&index).map_err(|source| ForgeError::Json {
        context: INDEX.into(),
        source,
    })? + "\n";
    img::write_file(&path, text.as_bytes())?;
    let record = ctx.ledger.records().find(|r| r.path == INDEX).cloned();
    if let Some(mut record) = record {
        record.bytes = text.len() as u64;
        record.dims = format!("{} brands", index["count"]);
        ctx.ledger.put(record);
    }
    println!("  > logos: TJX's own logo is in the index");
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
