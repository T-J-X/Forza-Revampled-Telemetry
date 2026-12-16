# AmgMbuxSuperscreen: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in this order: this `AGENTS.md`, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `AmgMbuxSuperscreen`, `amg_mbux_superscreen` (nickname "wide glass panel") |
| Build #, catalog row | build #8, catalog row 4 |
| Category, shelf | Supercar, shelf 3 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation`: the dash rebuilds one named real display as closely as the sources allow; step 1 produces a feature inventory of the real display and lists every deliberate change |
| The real display | the driver display of the E-Class generation that carries the MBUX Superscreen (W214, shown in 2023) in its Sporty style: red, with a central rev counter ("The five AMG dashes" table) |
| Views | cockpit only |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ✅ done: merged at `421334e3` on 2026-12-01 (PR #17). Merged is not accepted: TJX has not signed it off, and the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch |

## Who leads

Design Council hat **3B** (the phase 7 mapping puts Modern Digital 2027 under 3B; the six-lead panel ran the design director with hat 3B). Root AGENTS.md gives 3B the GT7 and motorsport telemetry dashes (`WindshieldHud`, `Gt7HoodPro`, `BoschDdu`, `PorscheAnalog`); this dash is not named there, so the family mapping decides. The director owns the Penpot page, the signature moments and the design part of the closing review.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens, the dash's own references and the reuse inventory before any board change. This dash skipped it before its boards (AHP1, KPR1 to KPR3 no); a rework does it first.
- DESIGN_BAR §2, the AMG MBUX rule: no housing slab by default (`housing::default_for` is `Some(false)`), red default accent through the `amgMbux` palette, keep the subtle dusk clouds and horizon on OLED black, and replace every slot Forza does not send with an original telemetry-driven idea ("MBUX but better").
- DESIGN_BAR §4: the limiter cue switches on the exact threshold frame, readouts hold by `fh6_kit::Hysteresis`, and no static part goes over 0.20 relative luminance (`visual-review static`).
- DESIGN_BAR §5: asset vetting at 1:1 (KPR8, KPR9), envelope and 1000+ hp and square-emblem checks (AHP11), the 3x macro crop (AHP12), parked/dimmed GPU cost (OOP9), `bezel::level_alpha` over clear pixels (OOP11), edge transitions and gear 10 (DGM14), goldens on WSL lavapipe only (DGM13).
- [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The five AMG dashes": this dash recreates exactly one display (the W214 Sporty style) and never another AMG dash's. Only this dash has the wide glass panel. The logo zone shows the driven car's logo; no AMG or Mercedes mark is drawn. Red is a steady ramp and only the shift strip strobes. Where the older brief invents (the convex gear lens, the 3D trail map) the real display wins, and the driven-line map belongs to `AmgMbuxTrackPace` alone. This dash's `RESEARCH.md` holds the `Shared AMG MBUX notes` that the four later AMG threads read first.
- Target `recreation`: "the real display leads" (CLUSTER_PROMPT.md, "The bar"); every departure is listed in the handover.
- Supercar category, "A render must show": "A named car whose recognisable display parts are there. A production screen or dial, not a race logger."
- Family spec: one compact meter, the gear the largest glyph, frameless edges, the scale mapped to the car's shift rpm. Red as structure is allowed here only through the AMG exception (CATALOG "The five AMG dashes"; `modern-digital.md` "Do / Don't" now names it).
- "Real geometry and maths": this dash has no row there; its row is in the AMG table above. Its own physics (rain fall speed, water n 1.333 for the wet-road Fresnel, from `docs/specs/optics.md` [S23]) is cited in `RESEARCH.md`.
- The brief's Risk line (from CATALOG): the brief's 3D map could out-shout gear and speed. The map is not built; the same risk now applies to the crescents and the tunnel, which the reviews found leading the gear and speed (V4, V10).
- Flash and telemetry ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Flash and telemetry"): decoded and verified fields only; the puddle flags this dash reads in rain are not verified against the real game (HANDOVER "Real-game check C").

## TJX's words

TJX's words on this dash, oldest first. Some sources write "TJS"; the source's spelling is kept.

- 2026-11-28 07:07, on the first build (HANDOVER "History"): "i feel this doesnt lock it in properly id can be outside of a slab btw it needs to be what mbux is but better this applies to all mbux"
- 2026-11-28 07:08 (HANDOVER "History"): "never ever dont we always make in penpot first then code ?"
- 2026-11-28 07:41, on board v2 (HANDOVER "History"): "It looks nothing like how it should"
- 2026-11-28 08:17 to 08:19, on board v3 (HANDOVER "History"): "Okay so its still not 100% the same is it", "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter", "So many ideas you had when researching why am I doing this"
- 2026-11-28, a decision card on the palette (`docs/PROGRESS.md` decision log): "Red, like the real display"
- 2026-11-28 08:55, on the first v4 render (HANDOVER "History"; tjx-verdicts.md "Loved"): "It's so close to perfect"
- 2026-11-28 09:07 (HANDOVER "History"): "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on" and "And have the logo on the road"
- 2026-11-28 09:16 (HANDOVER "History"; tjx-verdicts.md "Loved"): "Just don't lose the clouds they look sick and will animate nice"; withdrawing the crescent-mesh limiter idea: "Actually no the portal is fine for that"
- 2026-11-29, on the v4/v5 render and boards (HANDOVER "History"; RESEARCH.md "Round v6"): "this looks like the temu version", "speak to your orchestrator design review over and over until even beter than mercedes", "the tunnel could be the rev limiter like the road starting to glow etc and justvery clean beating mbux", "just looks so shit mbus 1 to 1 but beter man", "just olock in in penpot"
- 2026-11-29 to 30, decision cards in the v6 design rounds (HANDOVER "Direction check"): "Keep refining" (after round 6), "Crescent depth pass" (after round 7), "Keep refining" (after round 8), "Go to merge" (after round 11)
- 2026-11-30, on the tunnel it shares with VisionSpatialGlass (HANDOVER DGM11): "Keep both tunnels"

On the AMG family (CATALOG.md, "The five AMG dashes", 2026-11-28): "multi versions of AMG MBUX i love this", "each version i want as close as possible". On the rejected v2 and v3 boards and the 2026-11-23 MBUX cluster, tjx-verdicts.md also records "looks nothing like MBUX". On every dash (tjx-verdicts.md, 2026-11-27): "2027 future not anything less".

## What it must never look like

- The rejected AMG work in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): boards v2 and v3 (part-for-part copies of the W214 display) and the 2026-11-23 MBUX cluster (a display that loosely cited the car). Neither a trace of the real screen nor a loose citation of it.
- "The temu version" (2026-11-29): cheap halftone, equal white ring strokes ("a slinky"), a coarse dot grid ("a speaker grille"), grey plastic scale slabs, a hard pasted horizon, a flat grey road with a hard edge (RESEARCH.md "Round v6", design review round 1).
- A housing slab, a backing panel or an opaque grey wash (AMG rule); flat clouds or no clouds (rejection pattern (g) in the handover).
- A sibling's look: `AmgMbuxSupersport` (electric blue, one round rev counter between torque and power wings), `AmgMbuxClassic` (two tube dials), `AmgMbuxTrackPace` (G-meter, timing column, the driven-line map), `AmgOneF1` (floating screen under wheel-rim shift lights), and `VisionSpatialGlass` (a glass rev tunnel framing a clear pane, no road). TJX kept both tunnels; this one stays the sky-and-road tunnel with weather and the road logo.
- Open findings to remove, not repeat: the road reading as a flat grey wedge with black wedges at the vanishing point, the Engine data dial as a flat vector disc, the red rings over the sky as an overlay, the crescents (rank 5) leading the gear and speed, a shift cue too small to see (a 94 x 5 px strip), the logo on the road under "rpm" (HANDOVER "Review panel"; audit 2026-12-01).

## Done means

The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` does not contain `Scaffold::new`. That holds today (merge `421334e3`). Done is not TJX's acceptance: the rework by the design sign-off board is still to come.

This dash's own bar on top of that:
- The signature moment, as shipped: the tunnel walls light far to near as the rev counter, the road glows from the horizon toward the driver near the limiter and holds steady on it, and only the 3 px horizon line and the strip under the gear strobe at 10 Hz. A driver must see the shift cue at a glance (the blind reader saw none: V5, V8).
- The cockpit view only, inside the 1440 x 560 envelope round the anchor (1920, 1835).
- The recognisable W214 Sporty parts: three zones (G-Force left, tunnel middle, Engine data right), two mirrored red crescents with pointed tips, torque and power scales outside them, the slanted light speed at the top, the selector place bottom right; the dusk clouds in every weather; the car's logo painted on the road.
- Tests that pin the zone table, the lunes, the weather maths and the static cap pass (`cargo test -p fh6-clusters amg_mbux_superscreen`), and gear 10 and `update()` get tests (TASK.md).
- Every other exit criterion: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (with `Shared AMG MBUX notes`) | exists |
| Handover | [HANDOVER.md](HANDOVER.md) | exists |
| Sources | RESEARCH.md, every point linked | exists; no Drive `references\SOURCES.md` (AHP1 no) |
| Reference photos | `mockups/references/AmgMbuxSuperscreen/` (`w214_sport_full.jpg`, `w214_sport_tunnel.jpg`; git-ignored, local only) | not in git; not found in `D:\FH6\dashes\amg_mbux_superscreen\research\` |
| Penpot page | master file "FH6 WheelDash v2 — Design System", page `07 · AmgMbuxSuperscreen`, board v6 ids in [README.md](README.md) | exists; page id not recorded |
| 4K masters | Google Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_superscreen\` (list in HANDOVER "Assets and masters") | the v6 Blender masters are not on Drive; Drive was not mounted on 2026-12-01, so its contents are unverified |
| Runtime assets | [assets/clusters/amg_mbux_superscreen/](../../../../../assets/clusters/amg_mbux_superscreen/) and its [ASSETS.md](../../../../../assets/clusters/amg_mbux_superscreen/ASSETS.md) | twelve files plus `prebuild/`; no master-name column |
| Recipe | [recipes/amg_mbux_superscreen.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_superscreen.rs) with `amg_mbux_superscreen/plates.rs` | exists |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) (rows naming `amg_mbux_superscreen`) | exists |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md): `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `power`, `boost` | exists; leaves out `idle_rpm`, `velocity` and the puddle flags read in rain |
| Goldens | `tests/golden/images/AmgMbuxSuperscreen_0[1-4]_*.png` | written on WSL lavapipe at `4b77a70` (commit `40fb1fb4`) |
| Handover shots | `docs/handover-shots/cluster-amg_mbux_superscreen-*.png` | six files |
| Renders | `mockups/AmgMbuxSuperscreen/` (git-ignored); the thread's at `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\amg-assets\mockups\` (moved from `E:\fh6-scratch` on 2026-12-08); the audit's at `D:\FH6\audit\2026-12-01\renders\AmgMbuxSuperscreen\` | exist outside git |
| `D:\FH6\dashes\amg_mbux_superscreen\research\` | copies of RESEARCH, HANDOVER, README, spec and the branch worktree's module folder | exists |
| `D:\FH6\dashes\amg_mbux_superscreen\boards\` | empty: no board export copied yet | empty |
| `D:\FH6\dashes\amg_mbux_superscreen\masters\` | asset-forge outputs and the branch runtime set; a `google-drive` folder holding board v2 SVGs and the v4-era Blender render folders | exists |
| `D:\FH6\dashes\amg_mbux_superscreen\renders\` | mockups, goldens from `main`, handover shots, the thread's scratch | exists |
| `D:\FH6\dashes\amg_mbux_superscreen\review\` | review images (cvd, flash, motion, mirror, panel seat crops) | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
