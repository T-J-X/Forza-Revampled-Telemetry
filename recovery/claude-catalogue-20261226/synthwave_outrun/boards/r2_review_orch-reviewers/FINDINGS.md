# SynthwaveOutrun board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). orch-reviewers spot-checked the seat's evidence. Findings and yes/no only: no scores, and no verdict in TJX's name.
Request: `D:\FH6\orchestrators\reviewers\requests\20261201-1800_SynthwaveOutrun_board.md` (Round 2). Renders: `..\r2\`.

## R2 changes

| Change | Lands? | Evidence |
|---|---|---|
| Gear below the horizon on the road, X 1920, cap 210 | yes | `02_mid_cruise_crop.png`: cap 210 px; the italic lean sits about 15 px right. Gear 10.3:1 (gate 7:1) in every cockpit state and 9.9:1 or better on the hood |
| 14 slats inside r 170, lit bottom-up with rpm | yes | 01 shows one slat, 02 about half, 03 all with the amber top. 02 and 03 now differ (R1's fault is fixed) |
| Logo-zone box and title removed | yes | none of either in any r2 crop |

## Request questions

- **Q1, a lit colour CRT behind a faceplate, not RetroCyber:** yes on identity. The scanlines, slot mask, bevelled faceplate and horizon haze read as a tube, and it has nothing of RetroCyber's chevron arc or ghost 888. Caveat: the sun, grid and mountains are flat vector fills, with no phosphor bloom and no bounce between lit parts (against ref_16).
- **Q2, the sun as the rpm cue:** yes (fixed).
- **Q3, crown fill left-to-right or outside-in:** NOT ASSESSED; the family spec decides it. The board fills left-to-right, like Out Run.
- **Q4, a brake cue in 04:** no. orch-reviewers confirmed it on `04_full.png`: 8 of 16 crown cells are lit cool white while the sun is about three-quarters lit, so the two disagree on rpm, and nothing reads as braking. Smallest fix: give braking its own element (for example the sun slats or the grid tinted amber) and keep the crown as rpm only. A red brake cue would clash with the red of the redline strobe.
- **Q5, hood:** yes on rank order (gear, speed, then odo and lap) and gear size (cap about 150). Daylight washout of the dim grid and mountains is NOT ASSESSED.

## V lines

| Line | Answer | Evidence |
|---|---|---|
| V6, gear 7:1 | yes | 10.3:1 (re-gated by orch-reviewers with ground, `glance_01_idle\`, `glance_03_redline_strobe\`) |
| V6, speed 4.5:1 | **no** | re-gated by orch-reviewers with ground (zone 2290,1700 300x200; dark p5 0.001, so the zone holds ground): 01 3.1:1, 03 4.3:1; the seat got 02 4.6:1 and 04 4.3:1. Hood: 2.8 / 4.0 / 3.6 / 3.7:1. The bright p95 is only 0.11–0.18 because the purple lower half of the numeral is too dark. Fix: lift the purple stop, or use a lighter two-tone ramp |
| V6, ODO and LAP 4.5:1 | **no** (if they carry driving information) | 2.1–2.2:1 (zone 1220,2000 260x60, ground held). Fix: raise the amber and the grey-blue by about a third |
| V6, crown | yes | 3.0:1 in 03 and 7.5:1 in 04; idle and 02 sit dark by design |
| V10, rank order | yes by eye | gear and shift cells first, sun second, labels last; the squint fade order is NOT ASSESSED |
| V11, static | yes | see the static line below |
| V12, colour means state | yes | red only in the redline crown; amber is the units colour. CVD views NOT ASSESSED |
| V17, materials nameable | partly | plastic bezel and CRT glass; the scene inside has no named hardware |
| V8, V20 | yes | sizes pass; no 20 px haze found |

## Static parts and the 2027 read

- **Static under 0.20 (#7C):** yes. `static` p95 is 0.067 against live 0.731. The three 0.904 areas inside the gear are the four stills sharing strokes, a tool artefact, not static.
- **Identity:** yes. Out Run grammar on a tube, apart from RetroCyber.
- **TV1, beside the Gt7HoodPro plate at 1:1:** no. The bezel is a flat grey-blue stroke with no chamfer or material depth.
- **TV2:** yes.
- **TV3, Blender or ComfyUI hardware:** no. The hero is a vector scene.
- **TV4, signature behaviour:** yes. The sun fills with rpm and the crown strobes.
- **TV5:** yes.
- **TV6, 2027 future:** no. It is a clean, legible poster behind a bezel.

## Open before Blender

1. Speed contrast (purple ramp).
2. ODO and LAP contrast.
3. A brake cue that is its own element.
4. The hero hardware: a rendered CRT cavity (curved tube glass, phosphor bloom, a bezel plate in Blender), lit inside by the live sun, grid and numerals. This is the Gt7HoodPro approach, and it is the Blender step itself, so it does not hold the board back.
