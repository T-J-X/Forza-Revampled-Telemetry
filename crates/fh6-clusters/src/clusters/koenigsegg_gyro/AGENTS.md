# KoenigseggGyro: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `KoenigseggGyro`, `koenigsegg_gyro` |
| Build # and catalog row | build #52, catalog row 11 (a rebuild) |
| Category and shelf | Hypercar, shelf 5 of 8 (`catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation`: rebuild one real display, the Koenigsegg Jesko SmartCluster, as closely as the sources allow; an owner must recognise it, and every deliberate change is listed |
| Views | cockpit only |
| Pattern-setter | no (the family's is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** (classic analog and horology). Root AGENTS.md gives 3B `PorscheAnalog` with "crisp 992 GT3 Weissach dial ticks, an illuminated needle hub and a sequential shift ring". For this dash 3B brings that horology finish to Koenigsegg's own analogue instruments (the Jesko's pendulum G-meter and the CC850 Chronocluster) and owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the Jesko references before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the shift strip follows real-hardware logic on the exact threshold frame; the turning frame, bezel and edge scales stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: envelope check (a 5:3 screen that turns freely fits only at 480 × 288), `1000+ HP` and square emblems (`AHP11`); a 3× macro crop of the polished bezel and hub (`AHP12`); gear `10` fits (`DGM14`); goldens on lavapipe in WSL only.
- Family spec: horology for a transparent OLED, one moving light, true-black faces, depth from stacked layers; every static surface ≤ 20% luminance; no digits under a needle path.
- Target rule (`recreation`): the real display leads; `RESEARCH.md` holds the feature inventory R1 to R21, and every departure is listed.
- Category line ("A render must show"): a mechanism, movement or structure seen working; every part looks machined, jewelled or raced.
- Maths: no row in "Real geometry and maths"; RESEARCH.md §4 gives the steering mapping, the envelope fit and the pendulum angle as test values.
- Telemetry honesty: roll and pitch are 0 in all 20 golden packets, so roll's sign and units wait for check C; until then the roll term comes from `g_lat`, clamped and labelled derived.
- Brief Risk line: ranks 1 and 2 (gear, speed, shift strip) stay level; a 'fixed ring' OSD toggle; the v1 hatched grey plate with empty boxes is never repeated.
- Pre-research corrections that win over the brief: the real wheel turns ±522°, not ±32°; the ring, horizon, W symbol and 13 chevron pods are not on the car; the real screen is 5:3 (108 × 64.8 mm).

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On its family and category, recorded in `D:\FH6\audit\2026-12-01\findings.md`:
- 2026-12-01, on the merged `PorscheAnalog`, the Classic Analog pattern-setter: "amater hour" (rework first).
- On the first build of the Hypercar sibling `AmgOneF1`: "nothing like the real life version".

On recreations, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- On copies of the real W214 display and a loose MBUX: "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; on having to supply the ideas: "So many ideas you had when researching why am I doing this".

On every dash, recorded in tjx-verdicts.md and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- `PorscheAnalog` as the audit found it: dials overlapping like stacked coasters, dark glossy plastic bezels with one thin highlight, flat dark grey faces with no print or crystal, a gear lens pasted over the scale (`D:\FH6\audit\2026-12-01\findings.md`).
- The v1 build of this row: a hatched grey plate with empty boxes (brief Risk line).
- An aircraft attitude indicator (horizon, pitch ladder, W symbol) that the Jesko does not have, unless the board keeps it as a listed departure (RESEARCH.md §1.3, §9).
- A part-for-part copy that misses the car's look, or an invention that loosely cites it (tjx-verdicts, the MBUX rejections).
- Family "Is not": navy or grey dial faces, knurled grey rings, a flat red blade on a red pivot dot.
- A sibling: `ValkyrieLmp1` (carbon yoke, blue round rev counter, ten LEDs), `PaganiHorologerie` (two dials in a tonneau), `BugattiTourbillon` (skeleton movement), `T50Floodlit` (one floodlit dial). Keep the three tells: a frame that turns with the wheel, a 5:3 window, a pendulum (RESEARCH.md §9 item 9).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: the frame turns with `steer` while the round central zone, the gear and the speed stay level (the Jesko's counter-rotation); in a drift the pendulum G-meter swings the other way.
- Limiter: only the shift strip strobes (recommended: the two indicator arrows fill and strobe). Gear change: a one-frame Light Speed swap with a short afterglow (RESEARCH.md §7).
- Recognisable parts: the polished 5:3 window, the round level zone with the segment ring and lime arcs, the gear at 12, the rpm band, the POWER (kW) and BOOST (bar) arcs, the speed stack, the four corner gauges, the car's logo or custom name in place of the engraved model name.
- Unit tests assert, without a GPU: θ = the board v3 clamp, steer × 0.1 limited to ±4° (orch-hypercar ruling, 2026-12-16; ±522° is the real wheel lock, not the frame tilt); the level content's screen angle is 0; pendulum 45.00° at 1 g and 0 at rest; boost 12 psi = 0.83 bar; the 660 × 396 screen and its frame stay inside the 1440×560 envelope at every angle.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `koenigsegg_gyro\references\SOURCES.md` (eleven entries) | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\koenigsegg_gyro\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | `assets/clusters/koenigsegg_gyro/prebuild/` (`manifest.json`, `sheet.png`, `sprites/instrument_ring_540_{0,1,2}.png`); the two 4096² swatches are masters | on `main` |
| Penpot page | `07 · KoenigseggGyro` | none yet |
| Board exports | `D:\FH6\dashes\koenigsegg_gyro\boards\` | empty |
| 4K masters | `D:\FH6\dashes\koenigsegg_gyro\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/koenigsegg_gyro/` | only `prebuild/` |
| Recipe | [koenigsegg_gyro.rs](../../../../../tools/asset-forge/src/recipes/koenigsegg_gyro.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows, all for `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/KoenigseggGyro_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\koenigsegg_gyro\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/KoenigseggGyro/`, then `D:\FH6\dashes\koenigsegg_gyro\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
