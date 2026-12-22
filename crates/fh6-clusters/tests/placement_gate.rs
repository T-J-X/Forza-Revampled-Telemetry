//! The placement gate: a host asks [`fh6_clusters::placement`] where a dash and its cover go, and
//! never builds either itself.
//!
//! `Layout::from_config` gives the view's own place, and `ScrimFit::from_config` the cover for a
//! dash that sits there. Both are wrong for a raised head-up display, but a host that calls one
//! compiles and looks right with every other dash, so no test of that host would notice. This
//! reads the source instead.
#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]

use std::fs;
use std::path::{Path, PathBuf};

/// What only the placement helper calls.
const CONSTRUCTORS: [&str; 2] = ["Layout::from_config", "ScrimFit::from_config"];
/// The helper itself.
const HELPER: &str = "crates/fh6-clusters/src/placement.rs";
/// The crates that define the constructors and test them, the helper, the module that sets a dash
/// into the car's binnacle (it gets the helper's layout, and its tests build plain ones), and this
/// gate.
const ALLOWED: [&str; 5] = [
    "crates/fh6-core/",
    "crates/fh6-kit/",
    HELPER,
    "crates/fh6-clusters/src/binnacle.rs",
    "crates/fh6-clusters/tests/placement_gate.rs",
];

/// The Rust files under `dir`, build output left out.
fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                rust_files(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The lines of `source` (numbered from 1) whose code calls one of [`CONSTRUCTORS`].
fn calls(source: &str) -> impl Iterator<Item = (usize, &str)> {
    source.lines().enumerate().filter_map(|(i, line)| {
        let code = line.split("//").next().unwrap_or_default();
        CONSTRUCTORS
            .iter()
            .any(|c| code.contains(c))
            .then_some((i + 1, line.trim()))
    })
}

#[test]
fn every_host_asks_the_placement_helper() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["crates", "tools"] {
        rust_files(&root.join(dir), &mut files);
    }
    let mut helper_calls = 0;
    let mut failures = Vec::new();
    for file in &files {
        let name = file
            .strip_prefix(&root)
            .expect("under the root")
            .to_string_lossy()
            .replace('\\', "/");
        let source = fs::read_to_string(file).unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
        if name == HELPER {
            helper_calls = calls(&source).count();
        }
        if !ALLOWED.iter().any(|a| name.starts_with(a)) {
            failures.extend(calls(&source).map(|(line, code)| format!("{name}:{line}: {code}")));
        }
    }
    // A moved folder must not turn this into a test of nothing.
    assert!(helper_calls >= 3, "{HELPER} was not read ({} files)", files.len());
    assert!(
        failures.is_empty(),
        "build these with fh6_clusters::placement::layout and ::scrim, which know the dash that sits \
         above the cockpit's own place:\n{}",
        failures.join("\n")
    );
}

#[test]
fn the_gate_sees_a_call_and_not_a_mention() {
    let source = "/// See [`Layout::from_config`].\n\
                  let a = Layout::centered(c, 1.0, size); // not Layout::from_config\n\
                  let b = fh6_kit::Layout::from_config(&cfg, &tokens, view, size);\n\
                  let s = ScrimFit::from_config(&cfg, view.fit_view());\n";
    assert_eq!(calls(source).map(|(line, _)| line).collect::<Vec<_>>(), [3, 4]);
}
