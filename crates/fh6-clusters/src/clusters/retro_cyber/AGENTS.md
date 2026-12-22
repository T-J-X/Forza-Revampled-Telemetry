# RetroCyber: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md), which hold the detail these four files point to.

## Catalog row

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this table, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `RetroCyber` (`retro_cyber`), `ClusterTheme::RetroCyber` |
| Build # / catalog row | 6 / 19 |
| Category and shelf | Retro, shelf 3 (`catalog.rs`) |
| Family | Sci-Fi (VFD dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md), hero frames [heroes/sci-fi/](../../../../../docs/design/heroes/sci-fi/) |
| Target | `recreation`: it rebuilds the Toyota Supra A70 "Panoramic Digital Meter" (1986 to 1993) as closely as the sources allow; every departure is listed in `RESEARCH.md` |
| Views | cockpit and hood |
| Pattern-setter | yes (★), for the Sci-Fi family's VFD dialect |
| Status, 2026-12-22 | `main` holds the first build (merged 2026-11-28, PR #9). Its rework (issue #102) is on `claude/rework-retro_cyber`, draft PR #168: board R2.4 passed, R2.5 with Lead · Design, code written for both; see [TASK.md](TASK.md) |

## Who leads

Design Council hat **3C** (sci-fi, retro, synthwave and abstract). Root AGENTS.md, Agent 3C, and the family spec ask for this recreation of the A70's meter since Lead · Design's ruling of 2026-12-16 (board R1, call 1). The real meter leads: its four photos in `RESEARCH.md` settle a question of colour, proportion or arrangement. Where a house rule and a photo differ, Lead · Design rules, and the ruling goes into `RESEARCH.md` in its own words (change K is one).

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens at 1:1 before Penpot or asset work; this dash's own goldens are one of the five ("authentic period VFD hardware cavity, phosphor emission, scanlines, filament wires"), so a rework changes a benchmark every other thread reads.
- DESIGN_BAR §3, the Retro rule: faithful period hardware (VFD phosphor and filaments rendered through optics, Blender and ComfyUI), and OSD keys in `config.extra` for the backlight or display colour (the VFD phosphor, as a physical filter or tube colour); a needle colour and a dial face colour only where the dash has a needle or a dial face (it has neither). Each key is listed in `spec.md`, `mod.rs` and `HANDOVER.md`, starts from the A70's colours, and keeps gear, speed and shift light readable in every choice.
- DESIGN_BAR §4: whole tach bars switch on the data's frame, the next bar dimmed by duty; the tach holds the bounce peak at the limiter (`PeakHold`); static parts at or under 0.20 relative luminance, except the lit frames (0.50) and the print (0.25), by the rulings in `RESEARCH.md` change K.
- DESIGN_BAR §5: GPU at or under 0.5 ms in every state, parked and dimmed included; a 3x macro crop of focal hardware (AHP12); goldens on lavapipe in WSL only.
- Family spec, Sci-Fi, VFD dialect: a true-black cavity, phosphor segments with 7 % ghosts, grid mesh and scanlines only over lit phosphor. The family's colours (phosphor cyan, magenta for the limiter) are not this dash's: it takes the A70's tubes (`RESEARCH.md`, row 12). "Is not" a flat framed rectangle, always-on scanlines over off pixels, rainbow bargraphs.
- Target `recreation`: one long low panel behind one smoked lens, separate VFD windows, the bowed band of thin bars between a ticked scale arc and a baseline with numerals along it, the arc's red zone, the big blue-green seven-segment speed with "SPEED" under it, the gauges between two ticked lines. Departures are `RESEARCH.md` changes A to L.
- Category Retro, "A render must show": one named instrument or display technology of its era, drawn as that technology really looks; realistic old-school meters faithful to the real period hardware, never stylised UI. Category note: the rebuild recreates the Panoramic Digital Meter of the Toyota Supra (A70).
- Real geometry and maths: no row in that table.
- Glass rule: the catalog's glass rule binds the Liquid Glass family and category and Apple Vision glass parts, not this dash. Its lens is still the kit's `OpticalGlass` and follows [docs/specs/optics.md](../../../../../docs/specs/optics.md): clear, smoked by absorption, a crisp edge, never a tint over black. The glass is drawn only along the lens's edge; its face is one gradient and one sheen.
- Psychedelic and Abstract colour law: not bound.
- Flash: only the last segment of the arc's red zone flashes, at most 42 px on its longest side with its halo: 10 Hz, 50 % duty, opening on its on phase, or the breath or steady light of the driver's limiter light setting. Everything else on the limiter reads `Signals::limiter_held`, the kit's half-second hold, so no large area ever flashes.
- Brief's Risk line: the mesh, filaments and scanlines must never light off pixels or moiré on the WRGB subpixels; they multiply lit phosphor only and are fixed in screen space.

## TJX's words

On this dash:
- TJX chose "local" for the stepped-outline surround render (2026-11-28, 05:27 UTC, the PC's own card, no cost; `HANDOVER.md` "Assets and masters").
- No TJX verdict on the look of this dash is recorded. The handover says TJX was hands-off and the self-review stood in for the direction check and sign-off. The dash thread's own transcript (a cloud session) was not found among this PC's sessions on 2026-12-01.

On the Retro category (`CATALOG.md`, "Retro wish", and the Retro rule in DESIGN_BAR §3):
- "Yes these old school ones that look realistic is what I'm looking for", "Retro" (TJX, 2026-11-28 10:53, on the SkylineR34Mfd research; `CATALOG.md`).
- "Yes and you can change for example needle color etc" (TJX, 2026-11-28 10:55; `CATALOG.md`).

Project-wide:
- "never ever dont we always make in penpot first then code ?" (TJX, 2026-11-28, `CLUSTER_PROMPT.md`). The first build's boards came after its code (the handover records Penpot was held by other threads); the rework's came first.
- "exactly we want 2027 future not anything less just modern in all fairness" (TJX, 2026-11-27, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- "force it to use blender and comfyui, we want the best not subpar" (TJX, 2026-11-23, `tjx-verdicts.md`).
- "Seriously make sure all threads are correct alot of work looks like shit" (TJX, 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`).
- "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (TJX, 2026-12-01, the brief of the thread "Dash docs + FH6 drive").

## What it must never look like

- Closest rejected patterns (`tjx-verdicts.md`, "Rejected"): procedural-only parts that look "straight factory"; flat modern widgets below the "2027 future" bar; murky or tinted glass over black.
- The Retro wish's opposite: a flat or stylised UI that only hints at the period.
- The before it replaced: an octagon tube with chevrons that copied no real car.
- The first build, as its reviews of 2026-11-28 and 2026-12-01 saw it: "a clean 2D display in a thin ring, with the shift pods looking added on"; unlit pods as dark tinted boxes and unlit segments as near-invisible smudges; a small rev block over 6 to 9 that read as a leftover; a white gear outside the VFD's colours; outline digits in the G readout; no car named; over the GPU limit.
- Boards R1 to R2.1 of the rework, which took the photos' lime scales for the live bars: yellow-green bars, grey printed gauge frames, four bars per 1,000 rpm.
- Siblings it must not be mistaken for: `SynthwaveOutrun` (the same VFD dialect), `GlyphDotMatrix`, `SkylineR34Mfd` and `GtrNismoMfd` (period Japanese displays in the Retro shelf), `PorscheAnalog`.

## Done means

- The Done rule (CATALOG.md, "The auto-chain", "Words with one meaning"): on a fresh `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. That already holds; a rework is done only when its own closing review and review panel are in `HANDOVER.md` and it is merged by AGENTS.md rule 16.
- This dash's own bar:
  - Signature moment: the ignition boot on the first `IsRaceOn` 0 → 1 (filaments warm 150 ms, 8 sectors left to right at 40 ms, all-segments self-test settling to ghost, gear and speed live from frame 1); at the shift point the arc's red zone, the band, the scale and the gear's halo step up on one frame, and on the limiter only the last red segment flashes.
  - Views: cockpit (1440 × 560 round (1920, 1835)) and hood (1760 × 400 round (1920, 1760)).
  - Values to assert in unit tests: ten bars per 1,000 rpm up to 12,000, each on its rpm; the scale's end at the first numeral at least 250 rpm over the limiter; red from the shift point with a mark on the limiter, at every limiter from 4,500 rpm to over 20,000; both states on their crossing frame and gone at an upshift; the flashing piece at most 42 px with its halo; the bounce hold of 0.1 s; the gear at 7:1 or more in every tube colour; at least 12 px of black between windows; the boot at 1 s or less.
  - Recognisable parts: the stepped lens outline (low strip, raised centre, smooth shoulders), the four windows in the A70's order, the bowed band of thin bars between its ticked lime arc and baseline with the numerals and "TACH x1000r/min" over it, the arc's red zone, the leaning seven-segment speed with ghost `888`, gauges between two ticked lime lines, all leaning 15° and the slip gauge mirrored, labels with pictograms over a rule that steps up once, after the slip gauge.
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | Exists on 2026-12-22 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (15 features measured on four photos, match table, changes A to L, gaps) | yes |
| Sources | the links inside `RESEARCH.md` (Toyota newsroom and Gazoo catalogue, owner teardowns, the three videos, the tube photo) | yes |
| Reference photos | `D:\FH6\dashes\retro_cyber\research\references\`: `bench_lhd.jpg` (frontal, LHD) and `jdm_dash.jpg` (angled, RHD, in the dark), with `SOURCES.md`; cars A and B are links only | yes |
| Penpot page | `07 · RetroCyber`, page `6fe75c5e-bb22-8084-8008-fd924684ddca` in file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`; board ids in `HANDOVER.md` | the first build's boards; the rework's final to come |
| Masters | `D:\FH6\dashes\retro_cyber\masters\` (Drive `FH6 WheelDash v2 - 4K Masters/retro_cyber/` holds the first build's) | yes |
| Runtime assets | [assets/clusters/retro_cyber/](../../../../../assets/clusters/retro_cyber/ASSETS.md): `phosphor_grain.png`, `surround_{cockpit,hood}_{l110,l160}.png`; the shared `assets/scifi/vfd_hex_mesh.png` | yes |
| Ledger rows | the folder's `ASSETS.md`; `assets/ASSETS.md` lines 937 to 942 | yes |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), row `RetroCyber` | yes |
| Goldens | `tests/golden/images/RetroCyber_*.png` and `RetroCyber_hood_*.png` (8) | yes |
| Handover shots | `docs/handover-shots/cluster-retro_cyber-*.png` (9 files) | yes |
| Renders | `mockups/RetroCyber/` (gitignored); `D:\FH6\dashes\retro_cyber\renders\`; audit renders `D:\FH6\audit\2026-12-01\renders\RetroCyber\` | yes |
| Boards | `D:\FH6\dashes\retro_cyber\boards\`: `r1` to `r25`, each review beside them in `*_review_orch-reviewers\FINDINGS.md`, the generators in `gen\` | yes |
| Rework plan and posts | `D:\FH6\dashes\retro_cyber\research\notes\PLAN.md` (the 36 findings against W1 to W16), `D:\FH6\dashes\retro_cyber\POSTS.md` | yes |
| FH6 drive folder | `D:\FH6\dashes\retro_cyber\` with `research\`, `boards\`, `masters\`, `renders\`, `review\` | yes |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
