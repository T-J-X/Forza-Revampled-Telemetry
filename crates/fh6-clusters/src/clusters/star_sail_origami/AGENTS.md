# StarSailOrigami: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `StarSailOrigami`, `star_sail_origami` |
| Build #, catalog row | 70, row 43 |
| Category, shelf | Apple Vision, shelf 4 (`catalog.rs`); moved there by the category review of 2026-11-28 (category note) |
| Family | Sci-Fi (FUI / film dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; one benchmark object in `RESEARCH.md`. The pre-research named the Miura-ori "2D Array" of Japan's Space Flyer Unit (1995), with the IKAROS membrane as the material reference |
| Views | cockpit (anchor (1920, 1835), envelope 1440×560) and hood (anchor (1920, 1760), envelope 1760×400; the scrim is forced to 0% on the hood) |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (sci-fi by the phase 7 mapping). Root AGENTS.md's 3C mandate (VFD cavity, chevron arc, ghost 888, octagon bay) is the VFD dialect of `RetroCyber` and `SynthwaveOutrun`; this dash speaks the family's FUI dialect and does not take those parts. Because the category is Apple Vision, the capsule's glass follows the 3A optics (the glass rule). The 3C director owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens (`LiquidGlass` for the capsule optics, `RetroCyber` for the family), this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: only the 16-pod strip strobes; the deploy lock engages on its latch frame; the hairline rpm scale and capsule rim stay under 0.20 relative luminance as static parts.
- DESIGN_BAR §5: AHP11 in both envelopes, DGM10 (Miura formulas and the light vector checked against Schenk and Guest and optics.md §7), DGM12 (memory across cockpit and hood switches), DGM14, lavapipe goldens in both views.
- The glass rule (CATALOG, "Glass, and the two glass categories"): the capsule is the kit's clear optical glass; its "alpha 44, 1 px rim" yields to computed alpha and the Fresnel rise at the bevel (RESEARCH.md §9 item 6); no frost, no flat tint, no painted rim, no fresnel band.
- Apple Vision "A render must show" (CATALOG Categories) and the category note: content at two or more real depths, which parallax proves, in both views; spatial, not frosted. The sail's panels tilt at real depths behind the capsule.
- Family spec (FUI dialect): hairline structure, procedural geometry, rationed greeble, glitch only as an event, the screen as a three-state machine; no glow on ranks 4 and 5.
- Real geometry and maths row (CATALOG, Apple Vision): rigid origami, the Miura-ori fold; H = a sin θ sin γ; S = b cos θ tan γ / √(1 + cos²θ tan²γ); L = a √(1 − sin²θ sin²γ); the span sets θ through the inverse so the tach stays linear; each facet lit by E = E₀ · max(0, n·l). Tests: a = b = 1, γ = 60°, θ = 30° give H 0.4330, S 0.8321, L 0.9014; every edge keeps its length; the Poisson ratio at θ = 40° is −1.76047.
- Pre-research corrections (CATALOG brief; they win): IKAROS was wrapped and spin-deployed, not Miura-folded, so SFU's 2D Array is the benchmark; the Telemetry line's linear 0 to 90° fold angle runs backwards (θ = 0 is flat) and makes the span non-linear (868 px instead of 340 at 25% rpm), so the span is linear and θ = arccos(s / (tan γ √(1 − s²))); S and L are half the unit cell; the light azimuth is −135° in code (the brief's 135 means the same direction, CATALOG "Flash and telemetry").
- Brief's Risk line: facet fill at 35% luminance or less, only the sail's two outer edges and the leading lit facet emissive, panels within glass alpha 64; span and fold straight from rpm through the ribbon spring with feed-forward; about 0.1 ms.
- Flash and telemetry (CATALOG): only the strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode; pitch and roll are decoded with offsets confirmed at check C, so the parallax keeps the felt-G fallback until verified.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists). No verdict is recorded on the Sci-Fi family.

On its category (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), both on `VisionSpatialGlass`, the Apple Vision category's built dash):
- 2026-11-28, the layered glass boards: "This is on path to being insane holy! Love this how it's going".
- A flat outline sheet of the glass pieces (date not recorded there): "This is ass".

On its target and every dash:
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, tjx-verdicts.md: "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A flat outline sheet ("This is ass", tjx-verdicts): the facets are filled, shaded quads with real normals, not wireframe.
- A wide reflective sheet that breaks the colour budget and makes rank 3 glow everywhere (the brief's Risk).
- A painted specular band that pretends to be optics: a flat sheet in this orthographic view has one uniform specular value (RESEARCH.md §4); the brief's crossing sheet is allowed only as a labelled, drawn, one-time effect.
- A frosted or tinted capsule; a flat framed rectangle, always-on scanlines, rainbow bargraphs (family "Is not").
- Gold foil and a star field: those belong to `Gt3RsApogee`; this sail stays silver aluminised film.
- Its siblings (RESEARCH.md §1): `GeodesicWell` (stroke lattice), `Lightpainter` (light trail), `TreadSeismograph` (strip charts), `VisionSpatialGlass` (four clear panes), `SolarisWarpCore`, `AeroPlasmaBlade`. Thumbnail test: a wide horizontal pleated sheet of alternating light and dark tiles behind a small glass capsule.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): the repeated skeleton of a centre gear lens, plain speed text, a bead row and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar, light from geometry then deploy lock: the span grows linearly with rpm from the 180 px stack to 1360 px; facets flip from dark to lit as their normals cross the light; one facet family glints near f ≈ 0.97; at the latch the sheet goes flat, all 48 facets share one tone and only the strip strobes; on an upshift the sail retracts with the rpm; at boot the capsule materialises in 200 ms, then the sail unfolds. All of it in both views, with parallax that proves the depth.
- Its unit tests assert (RESEARCH.md §4): dims(1, 1, 60°, 30°) = (0.433013, 0.832050, 0.901388, 0.554700); edge lengths and sector angle constant to 1e−12; ν_SL(40°) = −1.76047; θ(S(θ)) = θ to 1e−9; θ at the 180 px stack = 86.1804°; span linear in f; n·l at θ = 30° for the four families = 0.1811, 0.6318, 0.4816, 0.9323; all four equal sin 40° at θ = 0; closest approach to the half vector at θ = 24.94°.
- Recognisable parts: the 2 × 24 Miura sheet behind the gear, the squircle glass capsule on the bus with the gear (Saira 600, cap 200), the 36 px 16-pod strip, tabular speed under the bus, the unglowing four-quadrant sun-sensor G meter.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\star_sail_origami\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `star_sail_origami\references\` with `SOURCES.md` (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 15 entries in RESEARCH.md §2; one direct image URL (the IKAROS DCAM2 animation) | none saved locally |
| Penpot page | `07 · StarSailOrigami` in the master file | not created |
| 4K masters | `D:\FH6\dashes\star_sail_origami\masters\` (Google Drive as fallback); the pre-build master is in Drive `star_sail_origami/prebuild/` | dash masters: none |
| Runtime assets | [prebuild/manifest.json](../../../../../assets/clusters/star_sail_origami/prebuild/manifest.json), `README.md`, `sheet.png` | pre-build kit only; no runtime copy of the swatch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, the pre-build files |
| Recipe | [recipes/star_sail_origami.rs](../../../../../tools/asset-forge/src/recipes/star_sail_origami.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [StarSailOrigami_01_idle.png](../../../../../tests/golden/images/StarSailOrigami_01_idle.png) to `_04`, and [StarSailOrigami_hood_01_idle.png](../../../../../tests/golden/images/StarSailOrigami_hood_01_idle.png) to `_hood_04` | eight scaffold goldens |
| Renders | `mockups/StarSailOrigami/` (gitignored); `docs/handover-shots/cluster-star_sail_origami-*` | none; `D:\FH6\dashes\star_sail_origami\renders\goldens-main\` holds copies of the eight scaffold goldens |
| Boards | `D:\FH6\dashes\star_sail_origami\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
