# BugattiTourbillon board v2.2: orch-reviewers re-check (2026-12-08)

The request was 20261208 (orch-hypercar), a rework of v2.1. Under the pace hold (Update 7) one seat ran: hmi-design-director, hat 3B, on Sonnet. Its evidence is in `director\`. orch-reviewers re-ran `static` and the speed-window `probe` itself and opened `hand_04_x3.png`. Answers are findings and yes/no only, never scores or verdicts in TJX's name. Luminance is relative luminance on the 4K full frames. The cockpit envelope is x 1200..2640, y 1515..2075.

## The 15 v2.1 items

| # | Item | Fixed? | Evidence |
|---|---|---|---|
| 1 | Stray brushing stripes | yes | 0 px lit outside the envelope plus 40 px in all four frames (`stretch_*`, `stretch_env_02.png`) |
| 2 | Red wash | partly | threshold, range 9.25–10 and blur are right (`wash_03_x3.png`); median 0.040 against 0.028 unwashed is 1.15:1, so it reads by hue only |
| 3 | Stones | partly | lit #FE5D83 reads as the same stone lit; stone is Ø14, Ø17 with its setting, not Ø16 |
| 4 | Speed lume ends about 0.80R | **no** | at 96 km/h the lume tip butts the "100" numeral (`hand_04_x3.png`, confirmed by orch-reviewers); at 03 it sits under "250"; about 1.6–1.9:1 at the gate |
| 5 | Logo zone at least 48 px | yes | 48 px square in a 56 px plate |
| 6 | Labels | partly | numerals bigger; at the blur gate KM/H is about 2.7:1 and TOURS MINUTE X1000 about 1.9:1, under 4.5:1 (zones placed by hand) |
| 7 | Static p95 at or under 0.20 | **no** | see below |
| 8 | Six o'clock wheel | yes | `hub_rack_x5.png` |
| 9 | Hub plate round | yes | `hub_rack_x5.png` |
| 10 | Rack meshing | yes | the hub-side link is partly hidden under the bridge |
| 11 | Ruby departure logged | partly | in RESEARCH §11.z, but spec.md line 20 still says "red never becomes structure" |
| 12 | spec.md body | partly | line 11 leads with three dials; line 14 still says "One Ø520 skeleton dial … no satellites" |
| 13 | Hand split logged | yes | §11.z table |
| 14 | Window digits in a light weight | yes | done, but they now fail V6 (below) |
| 15 | Greyscale antialiasing | yes | `tours_x8.png` |

The four §11.z decisions are logged, and the board shows each as logged: the red-pink strip, the hands crossing the logo, the soft wash only over 9.25–10, and the bearing rubies kept.

## Lines

- **V6: no.**
  - The gear passes: 10.9 / 13.7 / 7.4 / 7.7:1.
  - The speed digits fail. At v2.1's zone (1930,1895,64x42) they read 2.4–3.6:1, against 4.4–5.6:1 in v2.1.
  - orch-reviewers' probe confirms the light weight is the cause: 29.6% of the zone lit at median #E5E5E5, against 44.8% at #FFFFFF in v2.1.
- **V10: no.** In the squint view the pink strip and the red arc merge into one mass, and the cream speed numerals outweigh the strip (`glance_squint_03.png`).
- **V11 / OOP5: no.**
  - orch-reviewers re-ran `static` over the four frames: p95 0.228, area 1 is the whole housing (1404,1515 1027x550). v2.1 gave 0.205.
  - Areas 2–8 are window-digit strokes that the four frames share, a known artefact of using only four pictures.
  - The cause is not isolated. Left, right, top and centre sub-regions match v2.1. The cream speed numerals and ticks are the largest bright static mass not yet tested.
- **V15: yes, both orders, against ref_11.** The light is inverted (silver housing against dark), a logged departure.
- **OOP2: yes.**
- **V17, TV1–TV3, TV6: no, unchanged.** These are flat SVG fills, and the Blender plate is pending.

## Smallest board fixes for v2.3

1. Static 0.228: mask-test the cream speed numerals and ticks (and add the sequence folder to `static`), then dim whatever puts it over 0.20.
2. Speed window digits: weight 400–500, or wider strokes, until they pass 4.5:1 at the gate (≥ 7:1 if they are a hero readout).
3. Speed lume: shorten it to about 0.74R, or dim the tip, so a gap of at least 6 px to the numeral ring shows at every speed.
4. "km/h" in the window: move it up 3–4 px off the curved bottom edge (`window_02_x4.png`).
5. Wash: if it must warn by luminance and not hue alone, raise its opacity from 0.45 to about 0.7 and keep the blur.
6. Stones: r = 8 for Ø16, or change the claim to "stone Ø14 / setting Ø17".
7. spec.md: rewrite lines 14 and 20 to the three-dial design and the ruby departure.
8. Labels: KM/H and TOURS MINUTE X1000 need a heavier or larger glyph under the 0.20 cap, or fold KM/H into the window readout.

## Not assessed

Motion (wash ramp, hysteresis, strobe phase), V4, V13, V16 and TV4 (cold reviewer and motion; deferred under the hold), and V12 / cvd (wash and stones are unchanged in kind).
