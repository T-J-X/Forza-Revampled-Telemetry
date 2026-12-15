# WindshieldHud: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the facts, the maths and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `WindshieldHud`, `windshield_hud` |
| Build #, catalog row | 27, row 16 |
| Category, shelf | Apple Vision, shelf 3 (`catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`: no real car; one named benchmark, the Mercedes-Benz S-Class (W223) AR head-up display (RESEARCH.md section 1), with the two-plane structure of the VW and Audi AR-HUDs recommended |
| Views | raised HUD only: anchor (1920, 1595), the user's height offset honoured |
| Pattern-setter | no (the family's is `TeslaAdas`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3D** leads by the phase 7 mapping (family ADAS & HUD). Root AGENTS.md lists `WindshieldHud` under **3B** ("Overhead AR Road-Map & GT7 Telemetry Director") with this mandate: a floating collimated projection raised 240 px on the sightline; under the speedometer and the gear reticle a live 3D perspective road-map ribbon from world position (bytes 244..255, the 120-point trail) plus forward curvature from velocity and yaw rate; braking zones shift cyan → amber → crimson; a drift slip-vector arrow; a wide sequential rev-limiter bar across the top crown. The catalog brief later set the zone colours to accent, caution and warning; the catalog wins.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the 38 px stave row strobes (10 Hz, 50% duty); the horizon and reticle hold steady; stepped zones engage on their exact thresholds; static strokes stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: measure GPU in the parked state too, keep goldens on lavapipe in WSL, check every constant against a primary source.
- The Apple Vision category line: a render must show "Content at two or more real depths, which parallax proves, or graphics fixed to the world. Spatial, not frosted."
- The category note: the trait is the virtual image placed 10 m out in the world; the collimated strokes stay; no glass panes. By CATALOG's glass section, an Apple Vision dash whose note says "no glass panes" stays a stroke display.
- The family's honesty rule: the packet carries no map or route, so the road ahead is predicted from the car's own motion and labelled as such, never drawn as map or sensor data.
- No row in "Real geometry and maths". Its own models (crown arc, stop point, lookahead, perspective, parallax) are in RESEARCH.md section 4.
- The brief's Risk line: contrast against sky and road is the failure mode; the gear passes 7:1 and the speed 4.5:1 in the blur gate; lit area at most 8% of the 1280 × 480 window; nothing below y +230; under 0.1 ms. Pre-research: at the pad cap of alpha 150 a white gear reaches 7:1 only over backgrounds of luminance 0.243 or less; 7:1 over white sky needs alpha 230 or more behind the glyph.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used. The brief says "procedural only", and RESEARCH.md section 8 proposes no bespoke asset yet.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread has run).

On the Apple Vision category, from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- On the `VisionSpatialGlass` Penpot boards (2026-11-28): "This is on path to being insane holy! Love this how it's going".
- On a `VisionSpatialGlass` flat outline sheet (date not given in the source): "This is ass".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-23, on early procedural-only previews (`tjx-verdicts.md`): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- An opaque box behind the symbols: v1 drew an opaque white box (brief, Risk). No plate, no frame, no glass pane.
- A flat outline sheet of thin wireframe shapes with no depth ("This is ass"): the two planes and the parallax must show.
- Map or route data it does not have: the road ahead stays a dashed, fading constant-curvature guess, and no ambient traffic appears on the windscreen (RESEARCH.md section 5, item 3b).
- Its siblings' parts: the pitch ladder and winged flight-path marker belong to `F35HelmetHmd`, gates and a remembered driving-line ribbon to `ArNavWayfinder`, clouds or haze over the sky to `AmgMbuxSupersport`; `Lightpainter` keeps apart by viewpoint and encoding (CATALOG, its Risk line).
- Procedural-only work ("straight factory").
- The concept skeleton the 2026-12-01 audit saw across concept dashes: a gear lens in the middle, plain-text speed at the side, a row of beads above, a wordmark below, large empty black.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/WindshieldHud/sequence/`: the staves fill outside-in while the horizon rpm core grows centre-out; at the shift rpm they meet, the crown closes into one arc in the shift colour and the reticle's four ticks snap 8 px inward; on the limiter only the stave row strobes; in a drift the ego chevron yaws to the nose while a 2 px slip arrow follows the velocity with β labelled.
- It draws round (1920, 1595), stays in the envelope with nothing below y +230, and honours the height offset.
- Its unit tests assert, without a GPU, RESEARCH.md section 4: crown radius 7208.0 px, 7.637°, 21 staves at 48.0 px pitch, a 38 px row; stop point 141.9 m and 5.38 s at 52.75 m/s and 1.0 g; lookahead 158.3 m and a 7.94 m offset at κ = 6.344e−4 /m; perspective angles 21.80°, 6.84°, 3.43° at 3, 10 and 20 m for h = 1.2 m; near-to-far parallax ratio 3.333.
- Recognisable parts of the benchmark: thin light symbols with no plate, a wide far window plus a narrow near band, content on the road in perspective, very few colours with red only for an imminent event.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`windshield_hud\references\`](https://drive.google.com/drive/folders/10sqCEtvdW1nt2gETAxoqjmy4LmxPXH-q) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\windshield_hud\references\` | seven images (`01_fa18_hud_gun_symbology.jpg` to `07_lexus_night_vision_hud.jpg`) |
| Penpot page | `07 · WindshieldHud` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\windshield_hud\masters\` | empty |
| Runtime assets | `assets/clusters/windshield_hud/` | does not exist; no pre-build kit (procedural only by the brief) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [`tools/asset-forge/src/recipes/windshield_hud.rs`](../../../../../tools/asset-forge/src/recipes/windshield_hud.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/WindshieldHud_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/WindshieldHud/` (gitignored); `D:\FH6\dashes\windshield_hud\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the four scaffold goldens |
| FH6 drive | `D:\FH6\dashes\windshield_hud\` with `research\`, `boards\`, `masters\`, `renders\`, `references\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` and `masters\` are empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
