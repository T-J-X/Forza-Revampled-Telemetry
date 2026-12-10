# BugattiTourbillon: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `BugattiTourbillon` (`bugatti_tourbillon`), display name "Bugatti Tourbillon" |
| Build # and catalog row | build #25, catalog row 9 (a rebuild) |
| Category and shelf | Hypercar, shelf 1 (the category's lead dash) |
| Family | Classic Analog ([classic-analog.md](../../../../../docs/design/families/classic-analog.md)) |
| Target | `recreation`: rebuild the Bugatti Tourbillon's instrument cluster (made by Concepto) as closely as the sources allow, so an owner recognises it; every deliberate change listed |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. Category note in the brief: no Bugatti is in the game's car list, so the driver picks this dash in the OSD, and its logo zone shows the driven car's logo.

## Who leads

Design Council hat 3B (classic analog and horology, by the phase 7 mapping). Root AGENTS.md gives 3B `PorscheAnalog`'s crisp dial ticks, illuminated needle hub and sequential shift ring; the family spec adds the horology line (Bugatti, Pagani, Koenigsegg): skeleton plates, guilloché and complications under one moving light.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`PorscheAnalog` for the family, read with the audit's findings on it) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: the real car shows no shift lights, so the jewel strip is the one house addition and the only part that strobes; hands move fast and stop dead like geared steppers; the window digits hold by hysteresis; the movement stays at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet the kit's swatch and jewel sprite at 1:1; 3× macro crops of hands, hubs, jewels and gear trains; envelope, 4-digit power and a square emblem in the logo zone; goldens on lavapipe in WSL only.
- Family spec (Classic Analog): true-black faces, depth from stacked layers (bezel, chapter ring, hands, sapphire), every static surface at or under 20% luminance, the `needle` spring with feed-forward (RESEARCH.md suggests a stiffer, near-critical spring for stepper hands); no navy or grey dial faces, no ghost 8s on analog faces.
- Target `recreation`: the real display leads (CATALOG "Order of authority"; CLUSTER_PROMPT step 1): three round instruments, concentric speed and rpm hands on the centre dial (speed to 550 km/h), a small digital window for speed and gear, power on the right, temperature, fuel and battery on the left, eight hands on eight steppers, visible gear trains and racks, skeletonised titanium, sapphire and ruby, laser-cut ceramic-filled numerals, a milled aluminium case (RESEARCH.md R1 to R15).
- Category Hypercar, "A render must show": "A mechanism, movement or structure seen working. Every part looks machined, jewelled or raced."
- Real geometry and maths: no row. The gear kinematics (ω_out = ω_in · Π(z_driver ÷ z_driven), meshing wheels turning opposite ways) and the aliasing limits of RESEARCH.md §4 are still tested.
- Asset rules for 3D (CLUSTER_PROMPT): gyros, tourbillons and mechanisms that turn get real 3D from Blender (glTF through the mesh pass, or sprite sequences with normal maps).
- Brief's Risk line: v1 drew a grey plate with a gear smaller than its speed and a cog icon; the skeleton can become busy grey structure that fights the gear and wears the OLED, so the movement stays at or under 20% luminance and 12% of the envelope's lit area, with no bloom and no live depth of field; the jewels take the palette accent, not ruby red, so red never becomes structure; a mesh pass of at most 15k triangles, est. 0.1 ms, whole cluster est. 0.3 ms.
- Pre-research correction: the brief's "one dial, no satellites, no centre hand" and its tourbillon cage are not on the real car; for a recreation the real car wins and the brief needs updating; wheel rotation speed and fuel are now decoded; tolerances are 5 to 50 µm; sources disagree on 600, 650 or 2,000 parts and on 700 g or 600 g.

## TJX's words

On this dash: none yet. `tjx-verdicts.md` does not name it, and no thread exists.

On a recreation in its category: `AmgOneF1`'s first build was "nothing like the real life version" (TJX, recorded in `D:\FH6\audit\2026-12-01\findings.md`, section AmgOneF1).

On its family's pattern-setter `PorscheAnalog`, merged on `main`: "amater hour" (TJX, 2026-12-01, recorded in `D:\FH6\audit\2026-12-01\findings.md`, which adds "Rework first").

On every dash (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- Early procedural-only previews, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar".
- On the Gt7HoodPro hardware plate, 2026-11-28: "i like what you made" (rendered hardware kept dim, live data on top).

## What it must never look like

- v1: a grey plate, a gear smaller than its speed, a cog icon.
- Busy grey skeleton structure that fights the gear or burns the OLED.
- A single invented dial that an owner would not recognise as the Tourbillon's cluster ("nothing like the real life version").
- The audit's findings on `PorscheAnalog`, the family's failure modes: dials stacked like coasters, dark glossy plastic bezels with one thin highlight, flat dark grey faces with no printed-ink look or crystal reflection, a gear lens pasted over the scale, the speed shown twice.
- The audit's findings on `ValkyrieLmp1` (Hypercar): materials that read as blurred grey camouflage, gold rings that look pasted on with no contact shadow.
- Siblings: `PaganiHorologerie` (two equal dials, a date window, guilloché; its grande-date jump), `KoenigseggGyro` (a rotating ring), `RattrapanteSector` (a fan with a split hand).
- Ruby red as structure, or a toothed wheel that aliases into turning backwards.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moments: the limiter (only the jewel strip strobes; the rpm hand's lume tip burns steady `shift` past the redline) and the gear change (RESEARCH.md §7 recommends the retrograde drop: the rpm hand flies back and every gear in its train spins the other way at its ratio, then the window numeral changes; the brief's escapement beat is the alternative). The movement is still at idle.
- Unit tests, without a GPU: each drawn wheel's angle equals the hand angle times its ratio, and meshing wheels turn opposite ways; no drawn wheel passes its aliasing limit ((360 ÷ z ÷ 2)° per frame: at 60 fps 2.5 rps for 12 teeth, 1.0 rps for 30, 0.5 rps for 60); wheel radii 0.3538 m front and 0.3702 m rear; if the cage is kept, 0.746 rps at 100 km/h at wheel rps ÷ 16.
- Recognisable parts of the real cluster: the large centre dial with concentric speed and rpm hands and the small digital window, the two satellites, the visible gear trains and racks, skeletonised titanium with jewels under sapphire.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research; no photo was viewed |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins over spec.md, and the real car wins over the brief |
| Sources | Drive `bugatti_tourbillon\references\SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\bugatti_tourbillon\references\` | none on D:; RESEARCH.md §2 lists 15 images and two videos |
| Penpot page | `07 · BugattiTourbillon` | none yet |
| Pre-build kit | `assets/clusters/bugatti_tourbillon/prebuild/` | README.md, manifest.json, sheet.png and `sprites/` (`jewel_lens_30` with three keys); the `brushed_steel_linear` swatch is in the manifest |
| Masters | `D:\FH6\dashes\bugatti_tourbillon\masters\` | `prebuild-worktree\computed\` (chrome and gold Fresnel LUTs), not on `main`; no bespoke master yet |
| Runtime assets | `assets/clusters/bugatti_tourbillon/` | only `prebuild/` |
| Recipe | [bugatti_tourbillon.rs](../../../../../tools/asset-forge/src/recipes/bugatti_tourbillon.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | six rows for the `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/BugattiTourbillon_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/BugattiTourbillon/` (local); `D:\FH6\dashes\bugatti_tourbillon\renders\` | `renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\bugatti_tourbillon\boards\` | empty |
| Research copies | `D:\FH6\dashes\bugatti_tourbillon\research\` | README.md, RESEARCH.md, spec.md |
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
