//! The review-panel gate: a finished dash cannot pass `cargo test --workspace`, and so cannot
//! merge (`AGENTS.md` rule 16 step 3), until its six-lead review panel is on record.
//!
//! A dash counts as finished by the Done rule of `program/phases/07-cluster-factory/CATALOG.md`:
//! its folder holds `RESEARCH.md` and `HANDOVER.md`, and its `mod.rs` does not build a scaffold.
//! Once its `HANDOVER.md` also has a "Closing review" heading (`##` or `###`), it must have a
//! "Review panel" heading too, whose section names all six reviewers of `fh6-visual-review`'s
//! `references/panel.md` and the checker (TJS, 2026-11-28: "where is the 6 review panel gone
//! for every dash so I don't need to babysit").
//!
//! Only the closing panel counts: a "Review panel" heading after the last "Closing review" heading,
//! titled "Review panel" alone or with a note in brackets or after a colon, comma or dash. A
//! panel of an earlier step, such as "Review panel at the direction check", or one written
//! before the closing review, does not pass the gate.
//!
//! The gate keys on the closing review because the panel runs at the close (`CLUSTER_PROMPT.md`
//! step 10): a thread writes its handover at the direction check, long before, and merges
//! `origin/main` into its branch while it works, and the gate must not turn that red. The
//! closing review and the panel are written together at step 10, and the gate stays red from
//! the moment the closing review is written until the panel's section is, so a dash cannot pass
//! the merge gate with one and not the other. (Closing line 40 and the QA seat check that a
//! merged handover has its closing review at all.)
//!
//! The dashes in [`BEFORE_THE_PANEL`] merged before the panel rule existed and never had one.
//! The list is closed: a dash is never added to it, and a dash that gets a panel later must be
//! taken off it (the gate fails until it is), so the list only ever shrinks.
#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]

use std::fs;
use std::path::{Path, PathBuf};

/// Finished dashes that merged before the review panel became mandatory on 2026-11-28.
const BEFORE_THE_PANEL: [&str; 4] = ["bosch_ddu", "liquid_glass", "porsche_analog", "retro_cyber"];

/// Each reviewer the section must name, as the alternative spellings handovers use. A spelling
/// in [`Who::exact`] matches as a whole word with its case; one in [`Who::words`] matches
/// anywhere, ignoring case.
struct Who {
    role: &'static str,
    words: &'static [&'static str],
    exact: &'static [&'static str],
}

const PANEL: [Who; 7] = [
    Who {
        role: "design director",
        words: &["design director"],
        exact: &[],
    },
    Who {
        role: "HMI/UX",
        words: &["hmi"],
        exact: &[],
    },
    Who {
        role: "research scout",
        words: &["research scout", "scout"],
        exact: &[],
    },
    Who {
        role: "technical artist",
        words: &["technical artist", "tech artist"],
        exact: &["TA"],
    },
    Who {
        role: "Rust systems",
        words: &["rust"],
        exact: &[],
    },
    Who {
        role: "QA",
        words: &[],
        exact: &["QA"],
    },
    Who {
        role: "checker",
        words: &["checker"],
        exact: &[],
    },
];

fn clusters_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("clusters")
}

/// The snake names of the dashes the Done rule counts as finished, sorted.
fn finished_dashes() -> Vec<String> {
    let dir = clusters_dir();
    let mut done = Vec::new();
    for entry in fs::read_dir(&dir).expect("read the clusters folder") {
        let path = entry.expect("read a clusters entry").path();
        if !path.is_dir() {
            continue;
        }
        let module = fs::read_to_string(path.join("mod.rs")).unwrap_or_default();
        if path.join("RESEARCH.md").is_file()
            && path.join("HANDOVER.md").is_file()
            && !module.is_empty()
            && !module.contains("Scaffold::new")
        {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                done.push(name.to_owned());
            }
        }
    }
    done.sort();
    done
}

/// The text of the closing panel's section: the first "Review panel" section at heading level 2
/// or 3 after the last "Closing review" heading whose title is the closing panel's (see
/// [`is_closing_panel_title`]), up to the next heading of the same or a higher level. After the
/// last one, because a dash that was reworked closes again, and its older panel saw another build.
fn panel_section(handover: &str) -> Option<String> {
    let closes = |title: &str| title.starts_with("closing review");
    let mut to_come = 0_usize;
    section(handover, |title| {
        to_come += usize::from(closes(title));
        false
    });
    let mut closed = false;
    section(handover, |title| {
        if closes(title) {
            to_come -= 1;
            closed = to_come == 0;
            return false;
        }
        closed && is_closing_panel_title(title)
    })
}

/// Whether a heading title (lower case) names the closing panel: "review panel" alone, or
/// followed by a note in brackets or after a colon, comma or dash, and never a panel of the
/// direction check.
fn is_closing_panel_title(title: &str) -> bool {
    let Some(rest) = title.strip_prefix("review panel") else {
        return false;
    };
    let rest = rest.trim_start();
    let noted = rest.is_empty() || rest.starts_with(['(', ':', ',', '-', '\u{2013}', '\u{2014}']);
    noted && !title.contains("direction check") && !title.contains("direction-check")
}

/// Whether the handover has reached its close: it has a "Closing review" section.
fn closed(handover: &str) -> bool {
    section(handover, |title| title.starts_with("closing review")).is_some()
}

/// Only real Markdown prose is evidence. Fenced examples can contain headings or reviewer names
/// without recording an actual review. Track matching backtick/tilde fences (including longer
/// fences and up to three leading spaces), and omit their entire bodies from the gate.
fn prose_lines(handover: &str) -> impl Iterator<Item = &str> {
    let mut fence: Option<(u8, usize)> = None;
    handover.lines().filter(move |line| {
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() <= 3 {
            if let Some(marker) = trimmed.as_bytes().first().copied().filter(|&c| c == b'`' || c == b'~') {
                let width = trimmed.bytes().take_while(|&c| c == marker).count();
                let rest = &trimmed[width..];
                if let Some((open, required)) = fence {
                    if marker == open && width >= required && rest.trim().is_empty() {
                        fence = None;
                    }
                    return false;
                }
                if width >= 3 && (marker != b'`' || !rest.contains('`')) {
                    fence = Some((marker, width));
                    return false;
                }
            }
        }
        fence.is_none()
    })
}

/// The text of the first section at heading level 2 or 3 whose lower-case title `wanted`
/// accepts, up to the next heading of the same or a higher level. `wanted` sees every heading
/// title at level 2 or 3 in order until it accepts one.
fn section(handover: &str, mut wanted: impl FnMut(&str) -> bool) -> Option<String> {
    let mut lines = prose_lines(handover);
    let level = loop {
        let line = lines.next()?.trim_end();
        let hashes = line.chars().take_while(|&c| c == '#').count();
        if (2..=3).contains(&hashes)
            && line[hashes..].starts_with([' ', '\t'])
            && wanted(&line[hashes..].trim_start().to_ascii_lowercase())
        {
            break hashes;
        }
    };
    let mut section = String::new();
    for line in lines {
        let hashes = line.chars().take_while(|&c| c == '#').count();
        if (1..=level).contains(&hashes) && line[hashes..].starts_with([' ', '\t']) {
            break;
        }
        section.push_str(line);
        section.push('\n');
    }
    Some(section)
}

fn names(section: &str, who: &Who) -> bool {
    let lower = section.to_ascii_lowercase();
    who.words.iter().any(|w| lower.contains(w))
        || who.exact.iter().any(|w| {
            section
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|token| token == *w)
        })
}

fn handover(name: &str) -> String {
    fs::read_to_string(clusters_dir().join(name).join("HANDOVER.md")).expect("read HANDOVER.md")
}

/// What is missing from one finished dash's handover, if anything.
fn missing(name: &str) -> Option<String> {
    let handover = handover(name);
    let Some(section) = panel_section(&handover) else {
        return Some(format!(
            "{name}: HANDOVER.md has no closing \"## Review panel\" section after its \"Closing \
             review\" (a panel of the direction check does not count). Run the six-lead review \
             panel on the final build (fh6-visual-review references/panel.md: the six reviewers \
             and the checker), fix or report each confirmed finding, then write the section \
             (CLUSTER_PROMPT.md step 10, closing line 40)."
        ));
    };
    if section.trim().is_empty() {
        return Some(format!("{name}: the \"Review panel\" section of HANDOVER.md is empty."));
    }
    let absent: Vec<&str> = PANEL
        .iter()
        .filter(|who| !names(&section, who))
        .map(|who| who.role)
        .collect();
    if absent.is_empty() {
        None
    } else {
        Some(format!(
            "{name}: the \"Review panel\" section of HANDOVER.md does not name: {}. Each of the \
             six reviewers and the checker is recorded with its answers and findings.",
            absent.join(", ")
        ))
    }
}

#[test]
fn every_closed_dash_has_its_review_panel_on_record() {
    let failures: Vec<String> = finished_dashes()
        .iter()
        .filter(|name| !BEFORE_THE_PANEL.contains(&name.as_str()))
        .filter(|name| closed(&handover(name)))
        .filter_map(|name| missing(name))
        .collect();
    assert!(
        failures.is_empty(),
        "review panel missing for {} dash(es):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn the_list_of_dashes_before_the_panel_only_shrinks() {
    let done = finished_dashes();
    let mut stale = Vec::new();
    for name in BEFORE_THE_PANEL {
        let dir = clusters_dir().join(name);
        if !dir.is_dir() {
            stale.push(format!("{name}: no such dash folder"));
        } else if !done.iter().any(|d| d == name) {
            stale.push(format!(
                "{name}: no longer finished by the Done rule, so it is rebuilt and needs a panel"
            ));
        } else if missing(name).is_none() {
            stale.push(format!(
                "{name}: now has its review panel on record; take it off BEFORE_THE_PANEL"
            ));
        }
    }
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

#[test]
fn the_section_reader_finds_both_heading_levels_and_stops_at_the_next() {
    let doc = "# T\n\n## Closing review\n1. yes\n\
               ## Review panel\nDesign director, HMI, scout, TA, Rust, QA; the checker.\n\
               ## Cloud spend\nRust QA";
    let section = panel_section(doc).expect("level 2 section");
    assert!(!section.contains("Cloud spend"));
    assert!(PANEL.iter().all(|who| names(&section, who)));

    let doc = "## Closing review\n### Review panel (six leads)\nQA only\n#### detail\nmore\n## Next";
    let section = panel_section(doc).expect("level 3 section");
    assert!(section.contains("more"));
    assert!(!section.contains("Next"));
    assert!(!names(&section, &PANEL[3]), "\"TA\" is a whole word with its case");

    assert!(panel_section("## Review\n## Panel").is_none());
}

#[test]
fn a_handover_before_its_close_is_not_checked_and_one_at_its_close_is() {
    let direction_check = "# HANDOVER\n## Direction check\n### Decision: go\n## Work log\n";
    assert!(!closed(direction_check));

    let at_close = "# HANDOVER\n## Direction check\n## Closing review\n1. yes\n";
    assert!(closed(at_close));
    assert!(
        panel_section(at_close).is_none(),
        "closed without a panel fails the gate"
    );

    let nested = "## Verification\n### Closing review (step 10)\n";
    assert!(closed(nested));
}

#[test]
fn a_dash_that_closes_again_needs_a_new_panel() {
    let roster = "Design director, HMI, scout, TA, Rust, QA; the checker.\n";
    let once = format!("## Closing review\n1. yes\n## Review panel\nfirst\n{roster}");
    assert!(panel_section(&once).is_some_and(|s| s.contains("first")));

    let again = format!("{once}## Closing review (rework)\n1. yes\n");
    assert!(closed(&again));
    assert!(panel_section(&again).is_none(), "the panel saw the older build");

    let both = format!("{again}## Review panel (rework)\nsecond\n{roster}");
    assert!(panel_section(&both).is_some_and(|s| s.contains("second")));
}

#[test]
fn only_the_closing_panel_counts() {
    let roster = "Design director, HMI, scout, TA, Rust, QA; the checker.\n";

    // A panel of the direction check, written before the close, does not stand in for the
    // closing panel, whatever its title says.
    let early = format!("## Review panel (direction check, v3)\n{roster}## Closing review\n1. yes\n## Next\n");
    assert!(closed(&early));
    assert!(panel_section(&early).is_none(), "an early panel fails the gate");

    let early_plain = format!("## Review panel\n{roster}## Closing review\n1. yes\n");
    assert!(panel_section(&early_plain).is_none(), "the panel comes after the close");

    // After the close, a title that names an earlier step does not count either.
    for title in [
        "Review panel at the direction check",
        "Review panel (direction check)",
        "Review panel: direction-check round",
        "Review panels of earlier rounds",
    ] {
        let doc = format!("## Closing review\n1. yes\n## {title}\n{roster}");
        assert!(panel_section(&doc).is_none(), "{title:?} is not the closing panel");
    }

    // The titles merged handovers use still count, and an earlier panel is skipped for the
    // closing one.
    for title in [
        "Review panel",
        "Review panel (30 Nov, on head 9ad7f60; checker 1 Dec)",
        "Review panel (closing review, 2026-12-01, on 94417e4 = code of 2f8a4d6)",
        "Review panel: final build",
        "Review panel \u{2014} v14f",
    ] {
        let doc = format!(
            "## Review panel (direction check)\nnone\n## Closing review\n1. yes\n\
             ### {title}\n{roster}## Next\n"
        );
        let section = panel_section(&doc).unwrap_or_else(|| panic!("{title:?} is the closing panel"));
        assert!(PANEL.iter().all(|who| names(&section, who)), "{title:?}");
        assert!(!section.contains("none"));
    }
}

#[test]
fn fenced_examples_are_not_closing_reviews_or_panels() {
    let roster = "Design director, HMI, scout, TA, Rust, QA; checker.\n";
    assert!(!closed(&format!("```markdown\n## Closing review\n{roster}```\n")));
    for fence in ["```", "~~~"] {
        let doc = format!("## Closing review\nDone.\n{fence}markdown\n## Review panel\n{roster}{fence}\n");
        assert!(panel_section(&doc).is_none(), "fenced example counted as panel");
    }
}

#[test]
fn pseudo_heading_is_not_a_panel_receipt() {
    let doc = "## Closing review\nDone.\n##Review panel\nDesign director, HMI, scout, TA, Rust, QA; checker.\n";
    assert!(panel_section(doc).is_none(), "a heading needs the Markdown separator");
}

#[test]
fn a_longer_fence_preserves_the_actual_final_panel() {
    let roster = "Design director, HMI, scout, TA, Rust, QA; checker.\n";
    // The short inner fence does not close the outer fence; its fake later close is not a review.
    let valid = format!("## Closing review\n## Review panel\n{roster}   ````markdown\n```\n## Closing review (example)\n````\n## Next\n");
    let actual = panel_section(&valid).expect("real panel before fenced example");
    assert!(PANEL.iter().all(|who| names(&actual, who)));
    assert!(!actual.contains("example"));
}

#[test]
fn fenced_reviewer_names_do_not_establish_a_roster() {
    let empty =
        "## Closing review\n## Review panel\n```\nDesign director, HMI, scout, TA, Rust, QA; checker.\n```\n## Next\n";
    assert!(panel_section(empty).is_some_and(|s| s.trim().is_empty()));
}
