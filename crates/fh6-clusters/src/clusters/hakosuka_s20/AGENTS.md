# HakosukaS20: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `HakosukaS20` (`hakosuka_s20`), `ClusterTheme::HakosukaS20` |
| Build # and catalog row | build #48, catalog row 64 |
| Category and shelf | Retro, shelf 4 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md); pattern-setter `PorscheAnalog` |
| Target | `inspired` by the first Skyline GT-R, the "Hakosuka" (in the game as the 1971 Nissan Skyline 2000 GT-R): the KPGC10 hardtop binnacle leads, the PGC10 sedan is the second reference; keep its named parts, measured, and list every departure |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

[spec.md](spec.md) is an older copy (three small dials turned 12°, dials at ±250, crackle-black paint); the catalog brief (four stacked small dials, dials at ±290, black padded PVC) wins.

## Who leads

Design Council hat **3B** (classic analog and horology; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3B mandate for the family's `PorscheAnalog` asks for crisp dial ticks, an illuminated needle hub and a sequential shift cue; here they take the 1970 Japanese form: plain upright print, lamp-lit faces, a jewelled lamp row.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1 (`PorscheAnalog` is the family's rendered-dial golden, and TJX rejected it on 2026-12-01), the Drive `hakosuka_s20\references\` folder and the reuse gate before Penpot.
- **DESIGN_BAR §3, the Retro rule**: faithful, realistic period hardware (cowls, rims, printed faces, needles and hubs, flat lenses, lamp lighting) through optics.md, Blender and ComfyUI, never stylised UI; OSD `config.extra` keys for at least the needle colour, the backlight (here the lamp and its filter) and the dial face, starting from the real car's colours, each listed in `spec.md`, `mod.rs` and `HANDOVER.md`; gear, speed and lamps readable in every choice. RESEARCH.md §1.3 proposes the keys (`HakosukaNeedle`, `HakosukaFace`, `HakosukaLamp`, `HakosukaLampLevel`, `HakosukaBezel`, `HakosukaSurround`).
- **DESIGN_BAR §4**: the ten jewelled lamps fill outside-in and are the only part that strobes; the tell-tale and the drums behave like the period mechanisms; static cowls, rims and print at or under 0.20 luminance.
- **DESIGN_BAR §5**: KPR8 and KPR9 on the walnut, PVC and dial-print textures (raw material only); AHP11 envelope and square emblem; AHP12 macro crops of a hub, a rim and a drum window; OOP9 parked GPU cost; DGM10 every engine and period fact from its source; DGM14 gear 10 on the drum; DGM13 lavapipe goldens.
- **Retro category, "A render must show"**: "One named instrument or display technology of its era, drawn as that technology really looks: realistic old-school meters faithful to the real period hardware, never stylised UI." The Retro wish (CATALOG): real faces, printed scales and typefaces, real needles with hubs and shadows, the glass in front with its reflections, the light as it really lit.
- **Family spec**: depth from stacked layers and screen-space shadows; static surfaces at or under 20% luminance; dial numerals in Barlow Semi Condensed; no ghost 8s on analog faces; no digits under a needle path (the speed drums sit in the speedometer's face where the needle never covers them); `needle` spring with feed-forward.
- **Target `inspired`**: kept parts (RESEARCH.md §1): a row of separate deep black cowls with thin chrome rims, two big dials, four small dials stacked two high beside them, matt black faces with plain upright white print, lamp-lit through green filters, a black padded PVC dash with a walnut console. Departures: the drums, the tell-tale, the lamp row, the relabelled small dials.
- **Flash and telemetry** (CATALOG): only the lamp row strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; the scale follows the driven car's maximum rpm; fuel, torque, tyre temperature and distance are decoded, offset confirmed at check C (the brief's "no verified telemetry" sentence is out of date for fuel); models say `MODEL`.
- **No maths row**; the tests assert the spring and drum values of RESEARCH.md §4.
- **Risk line** (brief): the drum window is the brightest part and the faces stay under 20% luminance; a roll takes at most 120 ms; it must read as a 1971 Japanese panel (black with the wooden insert, bright thin rings, plain numerals, no carbon, no chrome flourish), not `PorscheAnalog`; perf about 0.25 ms.
- **Pre-research corrections** (the brief's "Checked by pre-research" line, which wins): redline 7,500 rpm on a 10,000 rpm scale; keep 1,197 KPGC10; black padded PVC with a walnut console, not crackle paint, so the kit's `crackle_black_paint` suits only `ZNismoSport`; four small dials; FUEL keeps its real dial, TEMP shows tyre temperature, OIL shows torque in kgf·m, the centre-zero AMP face shows longitudinal G; red zone, speedometer range and needle colour still open.

## TJX's words

TJX has given no verdict on this dash itself. On its category and family (each in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) unless noted):
- 2026-11-28, on Skyline twists (the brief): "some retro and some modern".
- 2026-11-28 10:53, on the `SkylineR34Mfd` research (the Retro wish): "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- 2026-11-28 10:55 (the Retro wish): "Yes and you can change for example needle color etc".
- 2026-12-01, on the merged `PorscheAnalog`, the Retro category's lead dash and the Classic Analog pattern-setter (`D:\FH6\audit\2026-12-01\findings.md`): "amater hour".

## What it must never look like

- **The rejected `PorscheAnalog`** (audit of 2026-12-01): overlapping dials like stacked coasters; dark glossy plastic bezels with one thin highlight and no depth between bezel, chapter ring and face; flat dark grey faces with no printed-ink look or crystal reflection; a gear lens pasted over a scale; speed shown twice (needle and a large figure filling the face). Here the speed drums sit small in the speedometer's face, and every cowl is its own object.
- **Stylised UI posing as retro** (DESIGN_BAR §3; the Retro wish).
- **A modern or European panel**: carbon, chrome flourishes, orange lume, italic type, a screen (RESEARCH.md, sibling note). Crackle paint is wrong for this car.
- **A lost gear**: two equal dials and a small centre window can lose it (brief's risk).
- **A sibling**: `SkylineR34Mfd` (1999, white italic numerals, a navy MFD), `GtrNismoMfd` (R35, carbon tach, blue LCDs), `PorscheAnalog` (five overlapping tubes), `ZNismoSport` (the RZ34's period-style pods), `T50Floodlit` (one floodlit dial).
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment works from telemetry: the tell-tale rides up with every pull, stays at the peak through the shift and returns when the next pull passes 3,000 rpm (RESEARCH.md §7 recommends small steps over about 400 ms, as a reset knob would move it); the drums roll one clean detent per change on `snap`, never left between two figures; on the limiter only the lamp row strobes.
- The unit tests assert, without a GPU, the values of RESEARCH.md §4: drum within 2% of its detent at 95 ms and within 0.5% at 120.6 ms; tell-tale fall within 2% at 139.3 ms on `light`; drum pitch 226.7 px and radius 360.8 px for cap 170 (128.0 and 203.7 px for cap 96); the torque fallback (118 kW at 7,000 rpm gives 161.0 Nm).
- The Retro OSD keys work and are listed in spec.md, mod.rs and the handover; the night lamp state passes the contrast gate at its dimmest.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 |
| Brief copy | [spec.md](spec.md) | older copy; the catalog brief wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\hakosuka_s20\references\` with `SOURCES.md` | PH1 to PH12 listed in RESEARCH.md §2; no sharp front-on KPGC10 dial photo found yet; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · HakosukaS20` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\hakosuka_s20\masters\` (Drive fallback) | empty |
| Pre-build kit | [manifest.json](../../../../../assets/clusters/hakosuka_s20/prebuild/manifest.json) | `worn_steering_wood`, `tube_ring_420`, `small_dial_ring_150`, `jewel_lamp_28_off`, `jewel_lamp_28_on`, `crackle_black_paint` (wrong for this car) |
| Recipe | [hakosuka_s20.rs](../../../../../tools/asset-forge/src/recipes/hakosuka_s20.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | thirteen rows for the prebuild folder; no per-dash `ASSETS.md` yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/HakosukaS20_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-hakosuka_s20-*` | none |
| Renders | `mockups/HakosukaS20/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\hakosuka_s20\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the four scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
