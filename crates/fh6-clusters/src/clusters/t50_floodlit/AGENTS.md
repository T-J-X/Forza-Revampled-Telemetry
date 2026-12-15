# T50Floodlit: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `T50Floodlit` (`t50_floodlit`), `ClusterTheme::T50Floodlit` |
| Build # and catalog row | build #43, catalog row 63 |
| Category and shelf | Hypercar, shelf 6 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md); pattern-setter `PorscheAnalog` |
| Target | `inspired` by the Gordon Murray T.50 (in the game as the 2022 Gordon Murray T.50): keep the named parts of its display, measured from the real car, and list every departure with its reason |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3B** (classic analog, horology, GT7 and motorsport; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3B mandate for the family's pattern-setter `PorscheAnalog` asks for crisp dial ticks, an illuminated needle hub and a sequential shift ring; this dash takes the same discipline for one floodlit dial.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1, the Drive `t50_floodlit\references\` folder and the reuse gate before Penpot. `PorscheAnalog` is the family's golden for rendered dials, and TJX rejected it on 2026-12-01 (below): measure against its finish, not its layout.
- **DESIGN_BAR §4**: the ten strip lamps fill outside-in and are the only part that strobes; the flood lamps' colour ramp is steady; static parts (ring, bezel, pane frames, labels) at or under 0.20 luminance.
- **DESIGN_BAR §5**: KPR8 and KPR9 on the brushing, leather and carbon textures (raw material only, never "dial" or "tachometer"); AHP11 envelope and a 1000+ HP figure in the power pane; AHP12 3× macro crops of the needle tip, the centre cap and a lamp hood; OOP9 parked GPU cost; DGM10 primary sources for every constant; DGM14 gear 10 on the Ø200 cap; DGM13 lavapipe goldens.
- **Family spec**: horology rendered for a transparent OLED under one moving light; true-black faces; depth from stacked layers and screen-space shadows; static surfaces at or under 20% luminance; dial numerals in Barlow Semi Condensed; no digits under a needle path; no ghost 8s on analog faces; `needle` spring with feed-forward. Here the "one moving light" is the two flood lamps, and the face is black where no light falls.
- **Target `inspired`**: kept parts (RESEARCH.md §1.3): one central round rev counter, side lighting only, a long machined aluminium needle, exact mirror symmetry, two equal plain panes either side, white on black, under hoods, a single orange lamp inside the dial, a bold scale. Departures: a shift strip, the panes' contents, the orange lamp's meaning, the scale from the driven car.
- **Hypercar category, "A render must show"**: "A mechanism, movement or structure seen working. Every part looks machined, jewelled or raced."
- **Maths row** (CATALOG, "Real geometry and maths", other categories): a point P at height h, lit from L at height H, lands at L + (P − L)·H ÷ (H − h). Tests assert that h = 0 leaves the point where it is and that the offset from the lamp grows by H ÷ (H − h). RESEARCH.md §4 adds: 1.111 for H 80, h 8; penumbra 2.67 px; falloff 0.052 at 6 o'clock; lamps at 4,815 and 8,185 rpm on a 0 to 13, 270° scale; end numeral 13 for 12,100 rpm; assert the torque formula, not a quoted figure.
- **Flash and telemetry** (CATALOG): only the strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; models are labelled `MODEL`; the scale follows the driven car's maximum rpm.
- **Risk line** (brief): the gear, speed and strip are emissive and carry ranks 1 and 2; the ring numerals pass the contrast gate with the lamps at their dimmest; shadows stay soft, never darker than 40% of the ring's lit level, drawn only on the ring; one dial, no tubes, visible lamps, mirror symmetry and a face black where no light falls, so it is not `PorscheAnalog` or `HakosukaS20`; colour from the tokens, never an invented GMA colour; perf about 0.2 ms.
- **Pre-research corrections** (brief's "Checked by pre-research" line, which wins): GMA's power figures differ by date; low lamps leave the dial bottom at about 5% of the top's light and the needle-tip shadow can leave the dial at 0 rpm; a physical penumbra is about 2.7 px, so "soft" needs a wider lamp; no photo was viewed, so the face, numerals, needle colour and lamp positions are unconfirmed.

## TJX's words

TJX has given no verdict on this dash itself. On its category, family and target:
- 2026-11-28 (the brief in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md)): "some hypercars and supercars inspiration clusters".
- 2026-11-28 (CATALOG, "Target"): "each chat though should first web search".
- 2026-11-28 10:55 (CATALOG, "Retro", used by RESEARCH.md §9 for this dash's customisation table): "Yes and you can change for example needle color etc".
- 2026-12-01, on the merged `PorscheAnalog`, the Classic Analog pattern-setter (`D:\FH6\audit\2026-12-01\findings.md`): "amater hour".

## What it must never look like

- **The rejected `PorscheAnalog`** (audit of 2026-12-01): dark glossy plastic bezels with one thin highlight and no machined metal; flat dark grey dial faces with no print or crystal; a black gear lens pasted over the scale and covering it; speed shown twice. This dash's bezel, chapter ring, needle and cap must read as machined aluminium, and the cap sits over the hub, never over the scale.
- **Family "Is not"**: navy or grey dial faces, knurled grey rings, a flat red blade on a red pivot dot, Forza's stock gauge scaled up.
- **Procedural-only hardware** (tjx-verdicts, rejected early previews: "force it to use blender and comfyui, we want the best not subpar").
- **A dead dial**: an instrument lit only by lamps can look dead on an OLED; the lamps' light falloff is the central trade (RESEARCH.md §4).
- **A second needle**: a hard or dark shadow reads as one.
- **A sibling**: `BugattiTourbillon` (three dials, skeleton bridges, jewels), `PaganiHorologerie` (two bright-metal dials in a crescent, portholes), `PorscheAnalog` and `HakosukaS20` (tube dials).
- **Animated panes**: the real screens are plain, white on black, "no fancy dancing graphics" (GMA, quoted in RESEARCH.md R7); only their values move.
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment works from telemetry: each lamp throws the needle's shadow on the chapter ring, computed every frame by the maths row; the shadows are long and wide at low revs, shorten as the needle climbs toward the lamps and fold under it as it passes between them; over the last tenth before the shift point the lamps turn from white to `shift`, steadily, so ring and needle change colour by light alone; on the limiter only the strip strobes.
- The unit tests assert the maths row and the RESEARCH.md §4 values without a GPU.
- Recognisable: one floodlit dial in exact mirror symmetry, two hooded lamps on the rim, two plain white-on-black panes, a single orange lamp in the dial.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28; no photo viewed |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\t50_floodlit\references\` with `SOURCES.md` | 13 references listed in RESEARCH.md §2; no image bytes saved; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · T50Floodlit` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\t50_floodlit\masters\` (Drive fallback) | empty |
| Pre-build kit | [manifest.json](../../../../../assets/clusters/t50_floodlit/prebuild/manifest.json) | `spun_aluminium_chapter`, `carbon_twill_pane_frame`, `dial_ring_480`, `centre_cap_200`, `leather_binnacle_black` |
| Recipe | [t50_floodlit.rs](../../../../../tools/asset-forge/src/recipes/t50_floodlit.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | nine rows for the prebuild folder (README, manifest, sheet, six sprites); no per-dash `ASSETS.md` yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/T50Floodlit_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-t50_floodlit-*` | none |
| Renders | `mockups/T50Floodlit/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\t50_floodlit\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the four scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
