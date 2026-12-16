# Gt3RsApogee: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `Gt3RsApogee` (`gt3_rs_apogee`), display name "GT3 RS Apogee" |
| Build # and catalog row | build #20, catalog row 54 (new) |
| Category and shelf | Supercar, shelf 2 |
| Family | Classic Analog ([classic-analog.md](../../../../../docs/design/families/classic-analog.md)) |
| Target | `inspired`: keep the named parts of the 992.1 Porsche 911 GT3 RS cluster (game ordinal 3781), measured from the real car, and list every departure with its reason |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3B (classic analog, horology, GT7 and motorsport, by the phase 7 mapping). Root AGENTS.md gives 3B `PorscheAnalog`'s mandate: crisp 992 GT3 Weissach dial ticks, an illuminated needle hub and a sequential shift ring. This dash keeps the 992 GT3 RS's recognisable parts but drops the hub on purpose (D1, D2 in RESEARCH.md).

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`PorscheAnalog` for the family) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the 12 docking lights strobe; the two yellow assist bars and the apogee marker stay steady; digits hold by hysteresis; static ring parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet the kit's sprites and textures at 1:1; check the envelope, 4-digit power and a square emblem; 3× macro crops of the ring, craft and fasteners; goldens on lavapipe in WSL only.
- Family spec (Classic Analog): one moving light over height and tangent fields, true-black faces, depth from stacked layers, every static surface at or under 20% luminance; the limiter strobe on the visor only and a steady wash from 92%; the `needle` spring (T 0.07, ζ 0.75, feed-forward).
- Target `inspired`: kept parts are the one physical rev counter between two side instruments, the gear and speed window in the dial, the 240° sweep with whole-thousand numerals, the shift assistant's two yellow bars, the yellow 12 o'clock mark, the Track Screen idea and the turned scale of the 992.2 (RESEARCH.md §1.1); departures D1 to D7 (RESEARCH.md §1.4).
- Category Supercar, "A render must show": "A named car whose recognisable display parts are there. A production screen or dial, not a race logger."
- Real geometry and maths row (CATALOG.md, "Other categories"): Kepler orbits, a transfer ellipse between two circles; r(θ) = a(1 − e²) ÷ (1 + e cos θ), a = (r₁ + r₂) ÷ 2, e = (r₂ − r₁) ÷ (r₂ + r₁); brightness by vis-viva v² ∝ 2 ÷ r − 1 ÷ a; r(0) = r₁, r(π) = r₂, and speed at the low point ÷ speed at the high point = r₂ ÷ r₁.
- Brief's Risk line: every space part does a driving job (the ball is the G and slip display, the plot is the shift coach) or is cut; the transfer plot never reads as a map or navigation; no warped grid (`GeodesicWell` owns it); the 3D ball moves only with real forces at rank 4 luminance; budget est. 0.25 ms (one mesh of about 2,000 triangles, two ellipses in chunks of 8 segments).
- Pre-research corrections: θ restarts at 0.59π to 0.86π after an upshift, so measure θ from each gear's learned landing rpm; "300 ms on the fast spring" cannot happen (fast settles in about 126 ms, slow about 272 ms); the real red zone starts at the limit, so "red zone ends at 12 o'clock" runs against the car; angular velocities are decoded, so real FDAI rate pointers are possible after check C; the target stays the 992.1 car.

## TJX's words

On this dash: "the gt3 rs inspired would look dope with an out of this world design" (TJX, 2026-11-28, recorded in the dash's brief in CATALOG.md).

On its family's pattern-setter: `PorscheAnalog`, merged on `main`, "amater hour" (TJX, 2026-12-01, recorded in `D:\FH6\audit\2026-12-01\findings.md`, which adds "Rework first").

On every dash (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- Early procedural-only previews, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar".
- On the Gt7HoodPro hardware plate, 2026-11-28: "i like what you made" (rendered hardware kept dim, live data on top).

## What it must never look like

- `PorscheAnalog`: no five tubes, no hub cap, no lenses in the bezel, no G plot in a tube (RESEARCH.md §1.3). The audit's findings on `PorscheAnalog` are the failure modes of this family to avoid: dials stacked like coasters, dark glossy plastic bezels with one thin highlight, flat dark grey faces with no printed-ink look or crystal reflection, a gear lens pasted over the scale, the speed shown twice.
- `AmgMbuxSupersport`: no flat torque and power wings; the side parts are round instruments with physical depth.
- `GeodesicWell`: no gravity-well lattice or warped grid.
- A costume: two ideas glued together with space parts that do no driving job.
- A navigation map: the transfer plot has no ground, no map lines, no latitude or longitude.
- Flat vector fills where the ring, craft, ball and fasteners should be rendered hardware.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moment, the transfer burn: through a pull the craft climbs its transfer ellipse, brightest at perigee, and reaches apogee exactly at the shift rpm with the rim marker at 12 o'clock; on the upshift the ellipse closes into the next gear's circle and a new ellipse opens from it; on the limiter only the docking lights strobe while the apogee marker holds a steady `shift`; in a drift the prograde marker slides by β while the nose marker stays centred.
- Unit tests, without a GPU: r(0) = r₁ and r(π) = r₂; with r₁ = 100, r₂ = 140, e = 1/6 and r(π/2) = 116.667; v(r₁) ÷ v(r₂) = r₂ ÷ r₁; θ = 0 at the learned landing rpm and π at the shift rpm; on the turned scale (9,000 / 8,730 / top 10,000) the limiter at +6.5° and idle 900 at −187.9°.
- Recognisable parts: one rev counter in the middle with a part each side, the gear and speed in its centre, two yellow assist bars, the yellow 12 o'clock index.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins |
| Sources | Drive `gt3_rs_apogee\references\SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\gt3_rs_apogee\references\` | none on D:; RESEARCH.md §2 lists 13 URLs to fetch |
| Penpot page | `07 · Gt3RsApogee` | none yet |
| Pre-build kit | `assets/clusters/gt3_rs_apogee/prebuild/` | README.md, manifest.json, sheet.png and `sprites/` (`rev_counter_ring_500`, `docking_light_off`, `docking_light_on`, each with three keys) |
| Masters | `D:\FH6\dashes\gt3_rs_apogee\masters\` | `prebuild-worktree\` (the kit sheet, sprite passes, `computed\` gold Fresnel LUT, gold matcap and heat-shield coating maps); no bespoke master yet |
| Runtime assets | `assets/clusters/gt3_rs_apogee/` | only `prebuild/` |
| Recipe | [gt3_rs_apogee.rs](../../../../../tools/asset-forge/src/recipes/gt3_rs_apogee.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | ten rows for the `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/Gt3RsApogee_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/Gt3RsApogee/` (local); `D:\FH6\dashes\gt3_rs_apogee\renders\` | `renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\gt3_rs_apogee\boards\` | empty |
| Research copies | `D:\FH6\dashes\gt3_rs_apogee\research\` | README.md, RESEARCH.md, spec.md |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.

## Direction since 2026-12-10 (overrides the space theme above where they differ)
TJX: "I was kind of expecting a more modern GT3 RS, like 2023." The target is the 2023 992.1 GT3 RS cluster, recreated and made better (board v8.3, Penpot page `07 · Gt3RsApogee`):
- The analogue rev counter is the hero: 5 at 12 o'clock, 24° per 1,000, a machined bezel, a turned numeral ring, a yellow needle on a silver hub, the GT3RS script on the face, and the navy digital window with speed and gear. It is flanked by two angled glass screens: the Track page (tyre temperatures, fuel) and the Chrono lap page.
- One rev device, the dial's own yellow tick track: lit yellow from 0.75 of `shift_rpm`, hot from 0.93, white-hot at the shift. Live red runs from `shift_rpm` to the limiter only from stage 3, plus a dim static red from the limiter to the top. At the limiter only the shift-to-limit sector changes, as long white-hot ticks on the on phase and red on the off phase; the build-up ticks never change colour. There are no pillar light bars and no filtered glows.
- Dropped: the attitude ball, the gimbal cage, the transfer plot and the docking lights.
