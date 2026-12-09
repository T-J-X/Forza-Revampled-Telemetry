# RattrapanteSector: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `RattrapanteSector`, `rattrapante_sector` (`ClusterTheme::RattrapanteSector`) |
| Build #, catalog row | 61, catalog row 36 |
| Category, shelf | Hypercar, shelf 7 of 8 |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `concept`: no named car; `RESEARCH.md` names the benchmark, the A. Lange & Söhne Double Split (ref. 404.032, calibre L001.1) |
| Views | cockpit + hood |
| Pattern-setter | no (the Classic Analog pattern-setter is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note, a pre-build kit is on `main` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3B** (classic analog and horology; phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root `AGENTS.md` Agent 3B asks of `PorscheAnalog`, the family pattern-setter, for crisp dial ticks, an illuminated needle hub and a sequential shift ring. This dash takes the horology finish and replaces the dial with a fan and two hands.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens (`PorscheAnalog` is the family's) and Drive `rattrapante_sector\references\` before Penpot; `kit-and-prebuild-reuse-gate` over the pre-build swatch.
- DESIGN_BAR §4: the baton chord fills outside-in and strobes like a shift strip; the split-hand capture switches on the exact gear-edge frame; the titanium rail, chapter arc and unlit batons stay at or below 0.20 relative luminance.
- DESIGN_BAR §5: envelope (the tip chord and the hood arc both break it as briefed, see below), 3× macro crops of the hands, pivot cap and lens (AHP12), gear `10` in the lens, lavapipe goldens.
- Family spec `classic-analog.md`: horology for a transparent OLED, true-black faces, one moving light, depth from stacked layers; "Is not" navy or grey faces, knurled grey rings, a flat red blade. Where the family spec lists "fresnel to 40/255, crescent 18/255, AR rim", `docs/specs/optics.md` §11 replaced it (RESEARCH.md §4.6).
- [optics.md](../../../../../docs/specs/optics.md) binds the sapphire lens although the dash is neither Liquid Glass family nor category: an uncoated sapphire face is about 8.8/255, never the brief's alpha 44; the crescent comes from the key light, never painted.
- Target `concept`: one benchmark (the Double Split); the thread searches the web first.
- Hypercar category, "A render must show": a mechanism, movement or structure seen working; every part looks machined, jewelled or raced. Category note: Hypercar through watchmaking, a split-seconds chronograph opened up and seen working, no named car.
- No row in "Real geometry and maths". The fan scale, coach bands, per-gear table and catch-up are its own modelled figures (RESEARCH.md §4).
- Pre-research corrections that win over the brief: the hood R 1000 arc is 426 px tall against 400 (needs R ≤ 938); the cockpit tip chord is 1441.7 px (R 878 or ±54.9°); "15 px per 100 rpm" is 10.8 on a 9,000 rpm car; 12 o'clock is the shift rpm (`Signals.shift_rpm`), not 85% of the range; catch-up holds 1.2 s then snaps on the `snap` spring (90% in 63 ms, no overshoot), not `fast`; the clutch in automatic is unconfirmed (check C logs it).
- The glass rule (Liquid Glass and Apple Vision) and the Psychedelic/Abstract colour law do not apply.
- Brief's Risk line: hands about 900 px long sweep across the game scene: clip to the envelope, fade the roots behind the gear lens, keep them ≤14 px wide, end at ±55°. The coach must never be mistaken for the live reading: the split hand is a 2 px accent hairline with no bloom.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family, Classic Analog: on the merged pattern-setter `PorscheAnalog`, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "amater hour". The audit's notes on it: five dials overlapping like stacked coasters, dark glossy plastic bezels with one thin highlight, flat dark grey dial faces, a gear lens pasted over the scale.

On its category, Hypercar: "some hypercars and supercars inspiration clusters" (2026-11-28, CATALOG.md, `T50Floodlit` brief). On `AmgOneF1`'s first build (findings.md; date not given there): "nothing like the real life version".

On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On all work (findings.md, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- The rejected `PorscheAnalog` look: dark glossy plastic bezels with one highlight, flat grey faces, a lens that covers the scale. Here the rail is rendered spun titanium, the hands rendered metal, the lens real sapphire.
- Procedural-only SDF hands and arc (the brief's "procedural only"); TJX rejected procedural-only work (tjx-verdicts). The pre-build swatch and the LIBRARY GAP parts make the hardware.
- A tinted or frosted lens, a painted crescent or rim.
- The split hand as a second live needle: no bloom, 2 px hairline, accent role, falls back to `ink` when `primary` and `accent` are within 25° of hue.
- Hands cutting through the road view outside the envelope.
- Its siblings (RESEARCH.md §1.3): `PaganiHorologerie` (two bright-metal dials in a crescent), `KoenigseggGyro` (a counter-rotating ring and pendulum G-meter), `BugattiTourbillon` (a round dial with gear trains), `SapphireMystery` (a floating hand in an invisible disc). No guilloché, gear trains or portholes here; only this dash has a fan and two hands that part and rejoin.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton, bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "Catch-up" in `mockups/RattrapanteSector/sequence/`: on the upshift the split hand freezes at the rpm of the frame before the gear edge, the arc to 12 o'clock fills by band (go ±100 rpm, caution ±300, warning beyond; arc length and ticks also carry it), holds 1.2 s, snaps down with no overshoot; a shot-group dot lands. At the limiter only the baton chord strobes and the main hand's lume core holds a steady shift colour; at idle both hands sit superimposed and still.
- Both views, inside their envelopes: cockpit fan at R 878 or ±54.9°; hood fan at R ≤ 938 or a narrower fan, as the board chooses.
- Unit tests assert, without a GPU: arc top y = −240 and ends y = +135.3 at R 880; tip chord 2 · R · sin(half-angle) ≤ 1440; hood sagitta R(1 − cos 55°) ≤ 400; px per 100 rpm (10.8 for 9,000/900, 14.1 for 7,000/800, 8.3 for 12,000/1,500, 23.0 for a 4,500 diesel); rpm_after = rpm_before · k_{g+1} ÷ k_g; band classification; the `snap` spring reaching 90% in 63 ms with no overshoot; the [f32; 5] shot ring.
- Recognisable parts: two long lance hands from a hidden pivot 640 px below the anchor, a 110° fan with its chapter arc, 15 lume batons on a straight chord with a double baton at the centre, the gear (Saira Condensed 800, cap 210) in a sapphire lens the hands pass behind, tabular speed in the right wing, the shot group, a titanium arc rail and the Michroma name.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\rattrapante_sector\references\` with `SOURCES.md`; direct image URLs in RESEARCH.md §2 | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · RattrapanteSector` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Pre-build kit | `assets/clusters/rattrapante_sector/prebuild/` (`manifest.json`, `README.md`, `sheet.png`) | on `main`; the swatch `spun_titanium_arc_rail` is master-only (4096², with `_normal` and `_rmh`) |
| Masters | `D:\FH6\dashes\rattrapante_sector\masters\` (Drive as fallback) | empty |
| Recipe | `tools/asset-forge/src/recipes/rattrapante_sector.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows for the pre-build files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/RattrapanteSector_*.png` | 8 scaffold goldens (4 cockpit, 4 hood) |
| Handover shots | `docs/handover-shots/cluster-rattrapante_sector-*` | none |
| Renders | `mockups/RattrapanteSector/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\rattrapante_sector\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 8 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
