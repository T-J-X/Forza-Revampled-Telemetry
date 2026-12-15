# SynthwaveOutrun: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `SynthwaveOutrun`, `synthwave_outrun` (`ClusterTheme::SynthwaveOutrun`) |
| Build #, catalog row | build #39, catalog row 20 |
| Category, shelf | Retro, shelf 7 (`catalog.rs`) |
| Family | Sci-Fi, spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) (listed there in the VFD dialect; the pre-research proposes a raster CRT dialect) |
| Target | `concept`: no real car. `RESEARCH.md` names one benchmark, Sega's Out Run (1986) on its colour raster arcade monitor, and the period hardware it is faithful to, Toyota's Electro Multivision colour CRT meter (1985). |
| Views | cockpit and hood. Cockpit: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515); the brief's letterbox is 1400 × 520. Hood: anchor (1920, 1760), envelope 1760 × 400 from (1040, 1540); the letterbox is 1700 × 400. |
| Pattern-setter | no (the family's is `RetroCyber`; the Retro category's lead dash is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3C**, the Retro-Futurist VFD and Cyberpunk Art Director; root `AGENTS.md` names this dash under 3C by name, with a mandate written for the VFD dialect (a 45° chamfered bezel round a black cavity with 2 px scanlines, a stepped rev arc, a ghost `888` speed, an octagonal gear bay). The pre-research moves this dash to a raster CRT so it cannot be mistaken for `RetroCyber`; that is a departure the 3C director decides on the board and the lead records in the family spec.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens (`RetroCyber` for the period cavity) and the Drive `synthwave_outrun\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §3, the Retro rule:** faithful, realistic period hardware through optics.md, Blender and ComfyUI, never flat or stylised modern UI posing as retro. The dash has no needle or dial face, so it exposes OSD `config.extra` keys for the display as a physical lamp and filter (phosphor set, mask, scanlines, glass, chrome, bezel; RESEARCH §1.4), starting from the period default, listed in `spec.md`, `mod.rs` and `HANDOVER.md`, with gear, speed and shift lights readable in every choice.
- **The Retro wish** ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Retro"): the concept dashes of the category (this one and `GlyphDotMatrix`) keep their idea but draw it as a real period technology would show it.
- **DESIGN_BAR §4:** the 14 sun slats and the 16-pod crown strip light on the exact threshold frame with 75 rpm hysteresis; only the strip strobes; the horizon heats steady. The grid and ridge are static when parked: `visual-review static` must keep them at or below 0.20 relative luminance, and RESEARCH §6 adds a standby raster or attract mode against burn-in when parked.
- **DESIGN_BAR §5:** envelope fit in both views (`AHP11`); parked and dimmed GPU cost (`OOP9`; the pattern-setter `RetroCyber` is over 0.5 ms on `main`, audit 2026-12-01); goldens on lavapipe in WSL (`DGM13`); a 4 px even scanline pitch against WRGB moiré (RESEARCH §9 item 3).
- **Family spec:** glitch only as an event (a convergence jolt, never on the gear), no glow on ranks 4 and 5, labels in Chakra Petch, the sector boot. The family reserves magenta `accent` for the shift and limiter, but the brief paints the sun's base in accent: the board resolves it (RESEARCH §9 item 2).
- **Category Retro, "A render must show":** one named instrument or display technology of its era, drawn as that technology really looks; here the colour raster CRT: scanlines whose width grows with brightness, a slot-mask phosphor screen, a thick tinted faceplate with its halo.
- **Real geometry and maths row** ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Other categories"): perspective of a ground-plane grid; a line at depth z sits f H_e ÷ z under the horizon, and on a curve shifts by κz² ÷ 2. With f = 900 px and eye height 1.2 m, lines at 5, 10, 20 and 40 m sit 216, 108, 54 and 27 px under the horizon (the pre-research checks these).
- **Flash and telemetry:** only the crown strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode); the sun never flashes. rpm, gear, speed, brake and lateral G are verified; distance travelled, yaw rate and world position are decoded, not verified: confirm at check C or use the fallbacks of RESEARCH §5.
- **Brief's Risk line:** the large lit sun threatens the colour budget and burn-in: at idle only one slat is lit at 20% luminance or less, slats sit at 70% alpha with 4 px gaps, warning red is never a slat colour, and the sun never flashes. The chrome cut must not cost legibility: speed keeps a minimum band luminance to pass 4.5:1, and the gear stays solid ink on a pad. Grid about 0.05 ms, total about 0.2 ms.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the Retro category,** 2026-11-28 10:53, on the `SkylineR34Mfd` research: "Yes these old school ones that look realistic is what I'm looking for", "Retro"; and 10:55: "Yes and you can change for example needle color etc" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Retro wish"; [RESEARCH.md](RESEARCH.md) §1.4 records the second as TJS).
- **On concept dashes,** 2026-11-28: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" (CATALOG.md, "Target").
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- A flat synthwave poster or stylised UI that only hints at the period (the Retro wish), or the old `Gt7HoodPro`'s swept cyan ribbons ("shit", [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- `RetroCyber` (VFD: bare segments, a hex grid mesh, filament wires, a smoked filter) or `GlyphDotMatrix` (round dots in dark wells under a red filter): no VFD mesh, no filament lines, no round wells here.
- The audit's findings on `RetroCyber`, the family's pattern-setter: over the GPU limit (p50 0.506 ms, p99 0.512 ms), unlit segments as near-invisible smudges, a white gear digit that breaks the colour set.
- The family's "Is not" list: a flat framed rectangle, always-on scanlines over off pixels, rainbow bargraphs, cyan, magenta and yellow at equal weight.
- A sun that floods the binnacle, a flashing sun or horizon, a red slat; a 60 Hz CRT flicker (never drawn).
- `assets/scifi/plate_synth_sun.png` (a flat 2048 px SDXL graphic) as the sun.
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a period colour CRT in the binnacle running a night-drive horizon in Out Run's grammar: a sliced half-sun behind the gear, chrome italic speed cut by the horizon, a perspective hairline grid below, a wireframe ridge of the car's own elevation, all with visible scanlines, a slot-mask screen, bloom on bright parts and a tinted faceplate.
- Signature moments: sunrise to the redline (each slat an rpm stage lit in the same frame, a full disc at the shift rpm); at the limiter only the crown strip strobes while the horizon is drawn with more beam current, 1 to 3 px with its halo, steady (RESEARCH §7, B); on an upshift a one-frame pulse runs out along the horizon at 4000 px/s and the new gear is repainted by a 33 ms scan band (RESEARCH §7, B).
- Both views exist: cockpit 1400 × 520 and hood 1700 × 400 letterboxes, with the grid band and sun radius scaled to the window height and an even scanline pitch.
- Unit tests assert, without a GPU: the row's 216, 108, 54 and 27 px; the nearest visible line at 6.75 m inside the 160 px band; the κ clamp of 0.035 per metre; at 30 m/s and 0.3 rad/s the 10, 20 and 40 m lines move 45, 90 and 180 px; two full-white neighbouring scanlines sum to at most 1; the halo diameter 3.49 t; the `config.extra` keys parse.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\synthwave_outrun\references\` with `SOURCES.md` (URLs only); `D:\FH6\dashes\synthwave_outrun\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Penpot page | `07 · SynthwaveOutrun` in the master file | not created; no IDs recorded |
| Pre-build kit | none (`kits.rs`: nothing layout-independent to make; its chrome bevel follows its font atlas) | none |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/synthwave_outrun/` | folder does not exist |
| Older shared files | `assets/scifi/scanline_2px.png`, `scanline_3px.png`, `phosphor_triad.png`, `plate_synth_sun.png` | on `main`; fallbacks or options only (RESEARCH §8) |
| Recipe | [synthwave_outrun.rs](../../../../../tools/asset-forge/src/recipes/synthwave_outrun.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\synthwave_outrun\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` | none for this folder |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/SynthwaveOutrun_0*.png` and `SynthwaveOutrun_hood_0*.png`; copies in `D:\FH6\dashes\synthwave_outrun\renders\goldens-main\` | 8 files (4 cockpit, 4 hood), drawing the scaffold |
| Renders, product page | `mockups/SynthwaveOutrun/` (not in git); `D:\FH6\dashes\synthwave_outrun\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\synthwave_outrun\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-synthwave_outrun-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
