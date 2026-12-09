# VisionSpatialGlass: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in this order: this `AGENTS.md`, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `VisionSpatialGlass`, `vision_spatial_glass` |
| Build #, catalog row | build #10, catalog row 2 |
| Category, shelf | Apple Vision, shelf 1: it leads the category (`catalog.rs`) |
| Family | Liquid Glass, spec [liquid-glass.md](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`: no real car; step 1 names one benchmark the visual review uses. RESEARCH.md §1 names it: a visionOS window with its ornaments (Apple HIG, WWDC23 10076), with Liquid Glass (WWDC25 219) as the material |
| Views | cockpit only |
| Pattern-setter | no (the family's is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ✅ done: merged at `28a8a7d` on 2026-11-30 (PR #20). Merged is not accepted: the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch |

## Who leads

Design Council hat **3A** (Liquid Glass, spatial and glass). Root AGENTS.md's 3A mandate: separate drops of clear synthetic sapphire (n_d 1.768, no frost) over OLED black, each a real optical object (`fh6_kit::OpticalGlass`), the light under the glass, thin rims from one studio that swing with lateral G, liquid behaviour by smooth union; never a frosted or tinted panel, a painted rim, sheen or fresnel band, or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: the five goldens (`LiquidGlass` first for optical glass), the references and the reuse inventory before any board change. This dash did not write the golden notes or the KPR inventory before its board (AHP1, KPR1 to KPR3 no).
- DESIGN_BAR §4: the pods fill on the threshold frame and readouts hold by `Hysteresis`; no static part over 0.20 luminance.
- DESIGN_BAR §5: asset vetting at 1:1 (the SDXL cabin master has invented lettering and an emblem, KPR9), the 3x macro crop (the pane's bevel stipple), parked GPU cost (OOP9), DGM14 resume, goldens on WSL lavapipe only.
- The glass rule (CATALOG, "Glass, and the two glass categories"): clear optical glass through `OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md), no frost, no flat tint, no painted rim, no fresnel band. It binds this dash twice: the Liquid Glass family and every glass part of an Apple Vision dash. Where the brief asks for "tint 36" or a "1.5 px chromatic split", optics.md wins.
- Apple Vision category, "A render must show": "Content at two or more real depths, which parallax proves, or graphics fixed to the world. Spatial, not frosted." Its rule: "Apple Vision: the content sits at depth or in the world."
- Family spec: light under the glass, domes as lenses, numerals where the lens tilts under 22°, pieces at least 3 blend lengths apart, the strobing strip at most 42 px tall, a black core (0.92) under pieces with numerals, labels dimmed by light (`Color::intensity`), only the shift strip strobes, upshift ripple, braking fusion, materialise over 200 ms by thickness.
- "Real geometry and maths" row: a turned pane as a homography, far-edge scale = d ÷ (d + w sin ψ); sideways shift through a slab = t · sin(θ − θ_t) ÷ cos θ_t per colour channel. Its tests must assert that a sapphire slab at 45° shifts red, green and blue by 0.39832, 0.39907 and 0.40057 of its thickness. No test in `mod.rs` asserts these today (TASK.md).
- The brief's Risk line: four translucent layers overlapping into a muddy grey stack, and digits on tilted panes failing the blur gate. Every digit sits on the untilted front pane; glass never on glass; summed glass alpha clamped where panes overlap; about 0.30 ms estimated.
- Flash and telemetry: verified fields only. Pitch, roll, yaw rate and tyre slip are not read; yaw is derived as lateral G over speed, the puck's tilt and halo from felt G and body slip.

## TJX's words

On this dash, oldest first (some sources write "TJS"; the source's spelling is kept):
- Before board v2 (the sources give no date), on the flat outline sheet (RESEARCH.md §9; tjx-verdicts.md "Rejected"): "This is ass"
- 2026-11-28 08:53 UTC, on the first-build sheet and the Penpot boards (HANDOVER "Direction check"; tjx-verdicts.md "Loved"): "This is on path to being insane holy! Love this how it's going"
- 2026-11-29, on the v4 render (RESEARCH.md §11; HANDOVER): "back to the drawing board (penpt i say) not bad but could be so much better"
- 2026-11-29, on the logo zone (RESEARCH.md §11): "car brands do have to change when you change car or the user can add there name in the OSD"
- 2026-11-29 and 30, on goldens (HANDOVER "Goldens", relayed by the coordinator): "Cloud lavapipe only", "WSL lavapipe here", "Yes, restart it", "Merge PR #76 now"
- 2026-11-30, on the tunnel it shares with AmgMbuxSuperscreen (RESEARCH.md §9; HANDOVER): "Keep both tunnels"

The rev tunnel came from TJX's words on the AmgMbuxSuperscreen board, not this one (tjx-verdicts.md): "subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".

On the Liquid Glass family ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): the pilot direction, 2026-11-27, "exactly we want 2027 future not anything less just modern in all fairness"; a murky single slab, "liquid ass"; the first flat-faced pilot, "2027 future not anything less".

## What it must never look like

- "This is ass": flat wireframe outlines of the glass pieces, nested grey frames with no depth. Board v5 made unlit rings four corner nodes for this reason.
- "liquid ass": one murky, frosted or tinted slab; any glass on glass that muddies the stack.
- Today's phone widgets: flat-faced glass pills and a disc with thin rims (the first Liquid Glass render).
- Siblings: `LiquidGlass` (separate drops over black, no window, tunnel or sky), `CarplayIsland` and `VisionPetals` (Apple Vision rows), `AmgMbuxSuperscreen` (a sky-and-road tunnel with weather; this one is a back-to-front rev tunnel framing a clear pane, no road).
- The audit's findings (2026-12-01): two rpm scales showing one value, the left one running 8 to 1; the logo inside the right slider's capsule under its scale; a dark shift strip whose unlit cells barely show; thin ray lines with dots at the four corners that carry no data. The panel's: on the limiter the alarm and the decoration in one violet; the lit tunnel outlasting the speed in the squint view; painted glints instead of light through the glass; no liquid fusion.

## Done means

The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` does not contain `Scaffold::new`. That holds today (merge `28a8a7d`). Done is not TJX's acceptance: the rework by the design sign-off board is still to come.

This dash's own bar on top of that:
- The signature moment: the Z-hop upshift (a glint hopping wing → pane → blade, 40 ms per layer, the pane receding 6 px, the new gear entering), parallax shear by layer with lateral G, the 16-ring tunnel filling back to front, and on the limiter only the blade's 15 pods strobing at 10 Hz. On show, the panes materialise back to front over 200 ms.
- Cockpit only, every piece inside the 1440 x 560 envelope round (1920, 1835).
- The maths row's values asserted by unit tests (0.39832, 0.39907, 0.40057 at 45°), and the far-edge scale either applied or the departure (tapered capsules, RESEARCH §9) written in the handover.
- Content at two or more depths that parallax proves; clear sapphire with crisp rims and moving highlights (V19).
- Every other exit criterion: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (sections 1 to 11, sources in §8) | exists |
| Handover | [HANDOVER.md](HANDOVER.md) | exists |
| Sources | RESEARCH.md §8 | exists; no Drive `SOURCES.md` (AHP1 no) |
| Reference photos | Drive `4K Masters/vision_spatial_glass/references` (R1 Apple Newsroom visionOS window, R2 WWDC25 Liquid Glass hero), never in the repo | Drive not mounted on 2026-12-01; unverified here |
| Penpot page | `07 · VisionSpatialGlass` (`347e5ae2-9e0b-80b1-8009-03925c3ac4cb`), v5 ids in [README.md](README.md) | exists; exports in `mockups/VisionSpatialGlass/board/` (git-ignored) and Drive `vision_spatial_glass/penpot_v2/`, `penpot_v4/` |
| 4K masters | Drive `vision_spatial_glass/` (`cabin_env_master.png`, `cabin_plate_master.png`, `cabin_px` to `cabin_nz.exr`) | listed in the handover; unverified here |
| Runtime assets | [assets/clusters/vision_spatial_glass/](../../../../../assets/clusters/vision_spatial_glass/) (`cabin_env.png`) and its [ASSETS.md](../../../../../assets/clusters/vision_spatial_glass/ASSETS.md) | one file; no pre-build kit (procedural only by its brief) |
| Recipe | [recipes/vision_spatial_glass.rs](../../../../../tools/asset-forge/src/recipes/vision_spatial_glass.rs) | exists |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | two rows |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md): `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `velocity` | exists |
| Goldens | `tests/golden/images/VisionSpatialGlass_0[1-4]_*.png` | written by the thread on WSL lavapipe (`f7057473`) |
| Handover shots | `docs/handover-shots/cluster-vision_spatial_glass-0[1-4]_*.png` | four files |
| Renders | `mockups/VisionSpatialGlass/` (on E: behind the worktree's junction); the audit's at `D:\FH6\audit\2026-12-01\renders\VisionSpatialGlass\` | outside git |
| `D:\FH6\dashes\vision_spatial_glass\research\` | copies of RESEARCH, HANDOVER, README, spec and the branch worktree's module folder | exists |
| `D:\FH6\dashes\vision_spatial_glass\boards\` | no board export copied yet | empty |
| `D:\FH6\dashes\vision_spatial_glass\masters\` | asset-forge outputs and the branch runtime set | exists |
| `D:\FH6\dashes\vision_spatial_glass\renders\` | mockups, goldens from `main`, handover shots, the thread's scratch | exists |
| `D:\FH6\dashes\vision_spatial_glass\review\` | review images (cvd, flash, motion, mirror, panel seat crops) | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
