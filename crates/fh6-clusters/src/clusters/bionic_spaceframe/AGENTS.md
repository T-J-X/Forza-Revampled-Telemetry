# BionicSpaceframe: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `BionicSpaceframe`, `bionic_spaceframe` |
| Build #, catalog row | 68, row 39 |
| Category, shelf | Hypercar, shelf 8 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `inspired`: keeps named, recognisable parts of a real car's display and departs on purpose. Step 1 produces the parts kept, measured from the real display, and every departure with its reason. Inspired by the Czinger 21C's printed node chassis (the 21C is not in the game); the pre-research found the 21C Spyder's NeuralNode as the closer target |
| Views | cockpit only |
| Pattern-setter | no (the family's is `BoschDdu`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** (classic analog, horology, GT7 and motorsport, by the phase 7 mapping). Root AGENTS.md's 3B section names the family's pattern-setter `BoschDdu` with "a sharper 16-LED CARTEK rev-limiter strobe and deeper carbon specular bevels": the strip discipline carries over; this dash's frame is titanium struts, not a carbon housing. The 3B director owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens (`BoschDdu` above all for tabular discipline and LED lens caps), this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: pods fill in hardware order and switch on the threshold frame; lap tiles fall back to verified free-roam data (power, boost, distance), never `---`; static struts and bosses at or under 0.20 relative luminance (the brief caps strut base at 12%).
- DESIGN_BAR §5: AHP11 (the frame inside the 1440×560 envelope), AHP12 (3× macro of node bosses and pods), DGM10 (titanium F0 and anisotropy mapping are unconfirmed in RESEARCH.md §4.3), DGM14 (no glint replayed on OSD close; no glint into or out of N or R), lavapipe goldens.
- Family spec: an honest race display; every lamp has a threshold, a priority and a real source; no lamp that can never light; colour only by exception; at the limiter only the strip and the REV cue carry the shift colour.
- Race Dash asset rule (CLUSTER_PROMPT.md "Asset rules"): pure professional; black, high contrast, exact data, strict grid alignment, tabular figures; shift lights and limiter behave like the real hardware.
- Target `inspired`: the 21C parts kept (RESEARCH.md §9 item 4: the rounded-hexagon speed frame, the shallow two-arc lens for the beam, amber end bars) and every departure (titanium not aluminium, metal not carbon struts, no screen, giant hub gear) written in `RESEARCH.md` and the handover.
- Hypercar "A render must show" (CATALOG Categories): a mechanism, movement or structure seen working; every part looks machined, jewelled or raced.
- Real geometry and maths row (CATALOG, "Other categories"): a Michell truss, members along principal-stress lines, θ_p = ½ atan2(2τ_xy, σ_xx − σ_yy), spirals r = r₀ e^(±θ); test: the two spiral families cross at 90° everywhere.
- Pre-research correction (CATALOG brief; it wins): the row should say "a couple (torque) at a hub", not "a point load"; the family spec's TC threshold needs about 1.0 in FH6's normalised slip; TC and ABS become SPIN and LOCK lamps labelled `MODEL` because FH6 sends no assist state.
- Brief's Risk line: every strut carries a module (stress-line recipe, at most 48 struts), static luminance at most 12%, the zen tier fades all but beam and hub; about 0.2 ms total.
- Flash and telemetry (CATALOG): only the pod strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode; tyre temperature, combined slip, lap fields and fuel are decoded with offsets confirmed at check C, not verified in the real game: say so in the handover.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists). No verdict is recorded on the Hypercar category.

On its family and target:
- CLUSTER_PROMPT.md "Asset rules", Race Dash family (date not recorded there): the Gran Turismo 7 in-car multi-function meter is "an insane example".
- 2026-11-28, CATALOG.md "Target": "each chat though should first web search".

On every dash:
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- Greeble: a lattice that pulls the eye from ranks 1 to 3 (the brief's Risk). Every strut ends in a node that carries a module.
- A wireframe of outlined tiles, iOS-button pods, decorative alarm lamps, five saturated hues at the limiter (family "Is not").
- Flat vector struts: the loved `Gt7HoodPro` plate is rendered hardware kept dim with live data on top (tjx-verdicts, Loved); procedural-only reads "straight factory" (Rejected).
- Stress shown as colour or fringes: that is `IsochromaticLoadPath`. Jewels and gear trains: `BugattiTourbillon`. Also distinct from `KoenigseggGyro`, `PaganiHorologerie`, `RattrapanteSector`, `T50Floodlit`, `ValkyrieLmp1`, `AmgOneF1` (RESEARCH.md §9 item 10). This is the only dash with no dial and no panel, whose open structure is the layout.
- A lamp named TC or ABS: FH6 sends no assist state.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): bare type on black with no instrument round it, large empty black areas, grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar, the load path: on an upshift a non-emissive glint (60% white peak) leaves the hub and runs down the strut chains to both column mounts at 4000 px/s; on a downshift it runs mount to hub; at the limiter the 10 pods strobe inside the 36 px beam strip while their node bosses hold a steady `shift` reflection; idle is still (constant G, frozen highlights); highlights slide along the struts with lateral G.
- Its unit tests assert (RESEARCH.md §4): θ_p − polar angle = 45.000000° in the torque-wheel field at the five sample points; tangents of r = e^θ and r = e^(−θ) meet at 90°; n = 8 spirals per family give 48 struts with crossings at 222.1, 329.0 and 487.2 px for r₀ = 150; arc length √2 (R − r₀) = 451.95 px, 112.99 ms at 4000 px/s; mounts at 469.57 px and 26.565°.
- Recognisable parts: two column mounts at (±420, +210), a top beam with a 12 px milled LED channel, a hub ring holding the `race` 800 gear at cap 240, speed in a left sub-node, lap tiles between right struts, four tyre nodes.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\bionic_spaceframe\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `bionic_spaceframe\references\` with `SOURCES.md` (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 14 entries in RESEARCH.md §2 (Commons Quail 2023 series, the 21C interior) | none saved locally |
| Penpot page | `07 · BionicSpaceframe` in the master file | not created |
| 4K masters | `D:\FH6\dashes\bionic_spaceframe\masters\` (Google Drive as fallback); the pre-build master is in Drive `bionic_spaceframe/prebuild/` | dash masters: none |
| Runtime assets | [prebuild/manifest.json](../../../../../assets/clusters/bionic_spaceframe/prebuild/manifest.json), `README.md`, `sheet.png` | pre-build kit only; no runtime copy of the swatch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, the pre-build files |
| Recipe | [recipes/bionic_spaceframe.rs](../../../../../tools/asset-forge/src/recipes/bionic_spaceframe.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [BionicSpaceframe_01_idle.png](../../../../../tests/golden/images/BionicSpaceframe_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/BionicSpaceframe/` (gitignored); `docs/handover-shots/cluster-bionic_spaceframe-*` | none; `D:\FH6\dashes\bionic_spaceframe\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\bionic_spaceframe\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
