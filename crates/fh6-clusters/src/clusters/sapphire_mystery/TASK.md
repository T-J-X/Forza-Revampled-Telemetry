# SapphireMystery: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0; on PR 93 until it merges).
- Board: Penpot page `07 · SapphireMystery`, round 4, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 4, drawing the scaffold.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH SapphireMystery` as its first line, the rule files of this folder, and what done looks like; open a draft pull request with the first push, its title starting with `SapphireMystery`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each Cited point of [RESEARCH.md](RESEARCH.md); identify what each uncaptioned aBlogtoWatch and SJX photo shows and look for the disc edge in photo 7; check the c-cut question (patent lead) and the lume decay law; fetch the photo URLs into the Drive references and `D:\FH6\dashes\sapphire_mystery\research\`. Add the five-golden benchmark notes and the sibling-uniqueness check against `LiquidGlass`, `VernierLoupe` and the other Liquid Glass dashes (`DGM11`).
- Done when: each "unconfirmed" item is answered with a source or marked still open with the reason.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\sapphire_mystery\references\`; still-open items are listed with reasons in section 0.3

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` (no kit; the kit's optics, `common/`, the hero library, the shared fonts and blue-noise tile) and write it into `RESEARCH.md`. Send the `LIBRARY GAP` lines for the horizon-ring environment and the lume index sprite to the pre-build thread through the coordinator; put the `OpticalGlass` thin-film coating request in the handover for the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0; the gap lines are not yet sent to the coordinator)

### 4. Step 2: Penpot board
On page `07 · SapphireMystery`, decide RESEARCH §9: no flat alpha, no painted crescent, the cabochon power (×1.15 oblate with the gear at cap about 165, or a hemisphere with the gear drawn after the glass), what the cabochon lenses (the lance's root and counterweight, or an inner index layer), the wake taper, the sweep angle and index count. Draw the 4 cockpit states as separate pieces with the wake, the limiter rim light and the cabochon refocus in the motion notes; check the 1440 × 560 envelope and a square emblem in the name zone (`AHP11`). Write the zone table at the top of `mod.rs` and the page and board IDs in `README.md`; export the boards to `D:\FH6\dashes\sapphire_mystery\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 4; exports in `D:\FH6\dashes\sapphire_mystery\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the cabochon sits on the pivot over a black core, a two-rate scale keeps the lower half free, and G moved left of the disc (section 0.2)

### 5. Step 3: ComfyUI
At least one bespoke ComfyUI asset that adds environment or normal detail around the glass, never inside it, vetted at 1:1 (`KPR8`, `KPR9`).
- Done when: it has an `ASSETS.md` row, is visibly used, and its master is in `D:\FH6\dashes\sapphire_mystery\masters\`.
- Done: no

### 6. Step 4: Blender and the computed environment
The applied-lume index sprite in Blender (day colour `#E3EBC4` with a lit pass) and the lance's metal parts; the horizon-ring-only studio environment computed in asset-forge (ring at 0° to 9° elevation, everything else black).
- Done when: the runtime files are in `assets/clusters/sapphire_mystery/` with `ASSETS.md` rows and the masters are on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the disc and cabochon as `OpticalGlass` with the environment gain at zero, the lance and indices live; render `02_mid_cruise` in the cockpit composite; run the direction check against the Rotonde and Model A photos; post `DIRECTION CHECK SapphireMystery`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: the `[f32; 48]` charge array with the rank taper, the 12 o'clock index charging in the shift colour at the shift rpm, the 13-dot strip, the rim lit only at the limiter, the cabochon refocus on a gear change, the G-dot, the dimming pad (alpha at most 140 × (1 − scrim)), the `config.extra` keys of RESEARCH §5. Unit tests: q = 1 ÷ e after τ; two half steps against one whole step to a relative 1e-6; 0.95919 per frame at 60 fps; q = 0.5 after 277 ms; `Profile::magnifier(115, n, n)` centre magnification n within 0.5%; no division by zero when `max_rpm` is 0.
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters sapphire_mystery` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU (sequence p99 and every state); the blur gate on the cockpit composite (gear at least 7:1, speed at least 4.5:1); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated (adds the G inputs); clippy and `rustfmt --check`; the live bench against a scaffold dash and the parked scenario.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/SapphireMystery/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows; the name zone shows the driven car's logo or the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the departures of RESEARCH §9 and the family-spec drift for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL SapphireMystery`, then merge by root `AGENTS.md` rule 16 and post `MERGED SapphireMystery · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
