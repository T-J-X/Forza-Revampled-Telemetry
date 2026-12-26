# ZNismoSport: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board R5 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `penpot` MCP on one writer | The measured numbers below, the four limiter pictures, the logo, the levels of the pods |
| Plates | `comfyui-hero-textures`, `film-grade-hardware`, `blender-hero-assets` | The table below, beside references 01 and 15 at 1:1, everything in one session |
| Code | `rust-best-practices`, `instrument-motion` | One geometry table for board, recipe and code. The screen reads instantly, the pods on their springs |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | `unwrap` on the tach for the redline at noon; every colour choice through `glance` |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-retro |

## Blender plan

Recipe `z_nismo_sport/housing.rs` on the branch (2026-12-22): the whole housing is one lit scene on the hero library, under the shared film rig. Dash top, three hooded pods with their hubs, the metal line, the walls and the lens rim shade each other.
- **Place:** a frame of 1440 x 570 px whose upper left corner is (-720, -330) from the cockpit anchor, (1200, 1505) on the screen. Pods at x -212, 0 and 212, y -224, R 78.
- **Heights over the glass:** metal edge 100 px, pods' rims 106, their faces 84, lens rim 14.
- **Output:** `housing_k0` to `_k2.png`, one for each position of the key, and `ring_light.png`: the light that the tach's ring throws on the metal, a layer of its own because it follows the revs.
- The older pods (v5, v5.1) came from a script of their own. It left the recipe and stays in Git at `7fb10d4f`; their plates go when the new ones have passed.

**The light of the housing (2026-12-23), `cabin()` in the recipe.** The film rig's small hard key burnt the thin metal and left leather, hoods and rings 4 to 19 times too dark, so the housing has its own light: broad panes where the car has its windows.
- `pane(name, [azimuth, elevation], [degrees across, high], shown)`: `shown` is what a mirror shows of it on the plate. A face tilted by t mirrors elevation 90 - 2t: the metal line's slopes, the rings' funnel and the leather's roll lean 27 degrees, for the key at 36.
- The windscreen stands behind the dash (elevation -28) and lights the hoods' crowns. In front of it (elevation 2) the pods threw a shadow across the metal line.
- Exposure -3.5: nearly all of the plate is black leather and plastic, and the knee (0.12 to 0.34) holds the thin metal.
- **The lens rim** leans 8 degrees inwards and mirrors a lamp of its own over the driver's shoulder. Leaning outwards it stood in the metal line's shadow.
- **Leather:** drawn-out pebbles of 5.5 x 3.2 px, slanted by 25 degrees, computed in `leather_tile`. Round pebbles read as bubbles, deep creases as cracks. `spec` has no effect on `mat::leather`.
- **Without the card:** `python D:\FH6\dashes\z_nismo_sport\renders\cpu_look.py <look folder> <name> [S=2] [box=x,y,w,h] [lamp.power=1.2] [material.rough=0.3]` draws `look_a_lamps.json` with grain, gloss and soft shadows in 1 to 4 minutes. On look test 1 it reads 1.07 of Blender in the middle, half of all zones 0.79 to 1.28 (`cpu_vs_blender.py`). It has no light that goes from part to part and reads a deep funnel too dark.
- **A look on the card:** `gpu-lock run --early D:/FH6/orchestrators/tools/looks.py --lane local --priority merge --thread "ZNismoSport" --job "..." --minutes 15 --wait-minutes 240 -- cmd //c "<look folder>\look.cmd"`. The scenes are read when its turn comes, so newer ones can still be put into the folder.

**The pod, measured on ref_01 with the same steps as the board (`measure_r5.py`, 2026-12-22).** R is the outer radius of the pod's ring: 91 px on the photo, 78 px on R5. The older numbers here had taken 94 and were 3% off or more.
- Satin ring 1.00 to 0.81 R, its thin bright line at 0.94, black groove, the step's lit lip at 0.76, its inner edge at 0.67, the face inside it. Scale arc 0.64, numerals 0.11 high. Hub dome 0.216, which is 0.31 of the face. Needle 0.556 out and 0.22 back, 0.048 wide.
- Hood: front edge 0.94 R above the centre at noon, crown out to 1.21 R, ends 0.285 R above the centre, near 9:30 and 2:35. Pod centres 2.73 R apart: 212 px.
- Light on the photo, linear: one gleam of 0.16 to 0.48 near 7 o'clock, the rest of the ring 0.001 to 0.05, the face 0.004 to 0.009, the hub 0.003 to 0.006. Everything but the gleam is close to black.

**The screen, measured on ref_15 and ref_19 with the same steps.** D is the radius of the dark disc, 148 px on R5.
- **The rev scale is uneven:** 0 at 126 degrees from noon, 27 degrees per 1,000 rpm up to 2,000 (straight down), then 36 per 1,000; 7,000 at noon, 8,500 at 54. The red zone runs from noon to that last tick, eight red grooves that fade inwards. The photo and R5 differ by 1.8 degrees at most.
- Ring light brightest at the disc's edge, half as bright at 1.037 D, gone at 1.12 D; closed on the car, weakest at 6 o'clock. About eight grooves from 0.98 to 0.83 D. Long ticks from 0.88 D, 0.029 D wide; short ones 0.016. Numerals 0.127 D high, their centres at 0.79 D. Emblem 0.35 D wide. "nismo" 0.52 D wide, 0.08 D high, 0.58 D above the centre. Needle 0.30 to 0.95 D.
- Row 1.85 D wide, 0.10 D clear of the disc, with three dim mirror rows under it. The car's cells are 0.036 D high; ours are 11 px, 0.074 D, for the glance.

**The housing, measured on ref_02** (D there is 168 px, centre 720, 402): screen from -3.07 to +3.12 D, metal edge at 4.2 D on both sides, its flat top from -2.26 to +2.2 D, lower corners at 2.7 D. R5 presses it together in height, so that the pods can stand on it.

**R5 as drawn, in 4K pixels:** pods at (1708 / 1920 / 2132, 1611), R 78; dial centre (1920, 1893), D 148; row y 1719 to 1730; gear centred at x 1706, cap 88 on baseline 1816, box 96 x 106; speed right-aligned to x 2285, cap 82; twin gauges at (1603 / 2237, 1937), r 76; logo 150 x 44 at most, centred on the dial; name centred 0.584 D above it, cap 15; strobe 30 x 9 in the red cell.

**What v14 adds (2026-12-22, Lead · Design's points of 22:19), for the code:**
- **Pod faces follow the units.** mph: BOOST in psi from -15 to 20, zero at 3/7 of the sweep, marks each 5 with one between, labels -15, -10, 0, 10, 20; POWER in x100 hp from 0 to 6, marks each 100 with three between. km/h: x100 kPa from -1.0 to 1.5, x100 kW from 0 to 4. G is the same in both, 0 to 1.5.
- **Strong cars get the same face with doubled figures** (BOOST to 40 psi or 3.0, POWER to 12 or 8, G to 3.0), chosen from the car's own stored values, only at a standstill or with the next car. The vacuum half of BOOST never doubles: no engine draws more than one atmosphere.
- **Labels** end a hair inside their mark: centre at `.523 R - (|sin| w + |cos| h) / 2 - .028 R |sin|`, w and h the label's size.
- **Needles:** pods 5 px, edge #F0793A, core #FF9654 over 72 % of the width (2.1 to 2.2:1 at the glance, 2:1 asked). Rev needle 5 px at .30 D to 8 px at .955 D, #FF6E4C with a core of #FF9C7E over 80 %, a soft black shadow under it (3.1:1 at the tip, 3.5:1 in the middle, 3:1 asked).
- **Red zone:** full light from the shift to `limiter_rpm`, 0.4 of it from there to the end mark (RL15's exception).
- **Gear 10:** the box keeps its right edge at x 1754 and grows from 96 to 165 px; the figures keep their height and stand in its middle.
- **Logo zone:** pictures show TJX's own pearl logo in its own colours, dimmed by light only (0.62, so 0.50 at the p95), without the name above it. In the game the zone follows the car. BAC, Hennessey, Radical and Apollo show the first word of their wordmark, cut from the thin file (`_mono`), 20 px high at most: the bold one closes C and S.

Three causes of the flat look are in the recipe: one key light and nothing else bright to mirror; a thin bead of dark plastic for a ring; and `TILT_DEG` 14, which pulls the hood's edge 21 px down (88 x sin 14). On ref_01 the ring is a circle, so its face points at the camera: tilt 0 to 3. Use the hero library: four large soft lights round the pods at 30 degrees, `sc.rig.exposure = -3.0`, then a soft knee with `img::cap_highlights` (commit `2e3b1a14`, not on `main`): from 0.12 to 0.35, the pods' ring included. All still parts go in one scene, so the hood shades the ring. Proofs at 48 samples beside the photo first, finals at 256.

From the back to the front:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Dash top | moulded soft skin with the pods sunk into it, `Part::mesh` | falls to black at both ends, a dark gap round each pod | leather grain of 3 to 5 px (ref_12): a ComfyUI plate in `mat::leather` | painted on R5 with the hood, the metal edge, the walls and the glass of ref_02 | the pods stand in it, not on a shelf |
| Edge, walls and lens rim | dash top's inner edge in satin metal, black walls down to the glass, a thin rim round the lens | on ref_02, linear: the metal line 0.29 to 0.32 at the top (5.3 px on R5), its left slope 0.37 to 0.43 (12.7 px), its right one 0.25 to 0.34 (10.6 px), the upright sides 0.007 to 0.022, the bottom 0.07 to 0.16. Leather 0.02 to 0.05 on the lit shoulder, falling to 0.002; walls 0.001 at most; lens rim 0.008 at the top, 0.02 to 0.06 at the left. The metal comes down to the caps of 0.20 and 0.35 | leather grain up to the metal | modelled in `housing.rs`; look test 1 waits for the card | walls under 0.005 down into the corners |
| Pod body | black tube behind the ring, `mat::matte` | a black crescent on each side below the hood's ends | none | not visible on v5.1 | the ring has a body behind it |
| Pod faces | matt black print base; the kit draws the print | the hood's shade over the upper half | `face_grain.png`, multiplied at 0.88 to 1 | passed Asset check | no pattern, only a matt surface |
| Hub | matte black dome, `Part::dome`: 0.31 of the face, 33 px at R = 78 | a small soft light at the upper left | none | v5.1 rendered at 20 px, too small | the needle runs over it |
| Pod needles | orange painted bar, square ends, a tail, `Part::extrude` with a small bevel | a lit top, a darker side, a dull red reflection on the wall past the tip | none | drawn on R5 | two tones along the bar at 3x |
| Lenses | flat clear glass, seated in the step | one pale band on the upper face | none | `pod_crystal_170` from the pre-build, to be scaled to the smaller face | a reflection, not a grey veil |
| Step | dark satin plastic, `Part::lathe` | one thin light on its outer lip | the stipple, seed 5703 | missing | a second ring at 3x, with the black groove outside it |
| Outer ring | dark satin metal, a funnel that slopes in, `Part::lathe`: proof `mat::machined_alu` at roughness 0.36 in its own colour and in [0.16, 0.165, 0.175], keep the one that matches | brightest opposite the key, near 4:30 to 5 o'clock, 0.35 at most; black under the hood | its bead grain; the photo shows no turning lines | painted on R5 | the ring reads as its own part at 960 x 540 |
| Hoods | moulded black shell with a thick curled lip, ends near 2:35 and 9:30, `Part::mesh` from 1.13 R at the back to 0.88 R at the lip | a broad sheen along the crown, the inner face falls to black, a shadow on the face below | the passed stipple; try the dash top's leather grain beside it, as ref_12 shows | v5.1 rendered. The lip hangs 45 px above the pod's centre, so it covers the ticks printed at 56 px | the whole scale is clear of the hood, as on reference 01 |
| Ring and grooves (screen) | one plate, tinted in code: the ring full of light with fine radial hairs, the dark grooved band | brightest at the ring's inner edge | the grooves | drawn on R5 (`ring.png`, max 0.27) | grooves visible at 1:1, no moiré |
| Flare and floor (screen) | hot white core, pink to dark red; its line runs on past the ring; rendered without the emblem | the floor under it catches the light | none | drawn on R5 (`flare.png`, max 0.36) | another car's logo can stand in it |
| Emblem (screen) | the driven car's logo, drawn live in the chrome of the car's Z: polished black with a bright edge. No badge goes into a plate (Lead · Design, 2026-12-22) | the flare behind it, its shadow on the floor | none | drawn on R5; seven logos tried, from Pontiac to BAC (`logos.png`) | reads as a rendered screen graphic, as on reference 15 |

## Motion plan

Rows marked **code** are written and tested at 60, 120 and 144 Hz (2026-12-22): `needles.rs`, `row.rs`, `readouts.rs` and `scale.rs`, which `screen.rs` draws, and `pods.rs` and `faces.rs`, which wait for the pods' plates. The others are proposals from the brief, the tokens, the sources named or [instrument-motion](../../../../../.claude/skills/instrument-motion/SKILL.md).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach needle | rpm | the token `needle` spring (0.070 s, 0.75) with feed-forward, none for 0.15 s after a gear change; it never passes the data | `Spring::update_tracking`; `Shape::needle` set on the 0.30 D circle, no tail, widest at its end at 0.95 D | **code** (`RevNeedle`) |
| Tach needle on the limiter | the bouncing rpm | under power it rests on the peak through a drop of less than 1.2 % of the limiter, held 0.1 s, then sinking at 400 rpm/s. A deeper bounce is followed: 3 % moves the tip 21 px, and a needle may rest through that only from 42 px on (rev-limiter spec, "Note on needles" under RL13). A lift or a gear change lets go on its frame | kit | **code** (`Rest`) |
| Groove light and ring fill | rpm | end exactly at the needle, no spring of their own | kit: white in the grooves (ref_19), pink in the ring | the grooves are **code** (`screen::dial`), the ring waits for its plate |
| Shift row | rpm against `shift_rpm` | on the car the pairs light about 2,400, 1,800, 1,200 and 600 rpm early (manual p. 5-26); ours at 0.66, 0.74, 0.83 and 0.91 of `shift_rpm`, full on that frame, off 120 rpm under with a 25 ms decay | slanted cells, mirrored at the centre | drawn on R5, **code** (`ShiftRow`) |
| Shift | `shift_rpm`, not with `no_shift_cue` | the whole row red and steady on the frame the needle reaches noon | the same cells | drawn on R5 |
| Limiter | `on_limiter` | 10 Hz, white-hot, on a core of about 30 px so that core and glow stay in 42; the other cells stay red | the core of the red cell: `Strobe` on a `StrobeClock`, so that it starts lit. The row's own look follows `limiter_held`, so a bouncing engine never flickers it | drawn on R5, 30 x 9 px, **code** (`ShiftRow::core`) |
| Pod needles | boost, power, the larger of the two G values | the brief wants the `needle` spring; keep it between its last place and the data, because the bare spring passes a step by 2.8%. A meter stepper does not overshoot and runs at about 600 degrees/s at most ([Switec X25 sheet](https://e2e.ti.com/cfs-file/__key/communityserver-discussions-components-files/38/X25_5F00_xxx_5F00_03_5F00_SP_5F00_E_2800_1_2900_.pdf)): cap it there | sprite with 8 lights round it, cross-faded by turn: `Painter::image` under `rotate_about` | **code** (`PodNeedle`: 600 degrees/s, boost and power smoothed over 0.10 s, G as it comes); that the car uses such a stepper is our reading |
| G pod's end stops | acceleration | clamp at the printed ends before any motion, so that a crash does not slam past them | sprite | **code** (`PodNeedle`) |
| Doubled figures | the most this car has done | a reading counts once it was held 0.25 s, so a crash does not; power also takes the trip's own peak. The figures change at a standstill or with the next car, and 0 stands in one place on both faces, so no needle jumps | print | **code** (`faces.rs`, `Range`) |
| Twin gauges and figures | pedals, tyres, speed | the hands are the game's own values, for a screen has no inertia. A pedal's figure changes at most four times a second, 0 and 100 at once; speed and temperature hold until they differ by 0.6. The tyre gauge shows the hotter tyre of each axle, in °C with mph too, as on the board (BoschDdu shows °F with mph), and the slip while the game sends no temperature | kit | **code** (`readouts.rs`) |
| Pod light | lateral G | crossfade of the three keys on the shared virtual light; the ring's bright side stays opposite the key | image blend | proposal |
| Start-up | first `race_on` | the pod needles sweep up in 0.40 s and back in 0.40 s, never under the live value, cut off above 1 km/h. The token's 0.35 s would be faster than the stepper over 230 degrees. The 370Z's pods sweep so ([service manual](https://zcca.org/wp-content/uploads/2025/10/MWI.pdf), MWI-26); the RZ34's timing is not recorded. The NISMO's red flash comes as a fade | kit, sprite | **code** for the sweep (`StartSweep`: 0.8 s in all); the fade is open |

## Reuse

- Not `common::needle_dial::DialScale` with `DialMode::Track`: it spaces the thousands evenly, the real scale does not. The dash has its own: `scale.rs`, with a glide for gears that have a shift point of their own.
- `common`: `HeroGear`, `TabularSpeed`, `VirtualLight`, `logo_zone`, `bezel::over_clear`.
- `fh6-kit`: `TickRing` for the four scales, `Shape::arc` for the white zone arcs. `LimiterCue` never flashes: it can warm the ring, not strobe the cell.
- `needles.rs` on PaganiHorologerie's branch (`241bf232`): a needle that stays inside its span, and a start-up sweep.
- `ref_19` holds 331 frames of the real shift row, 30 ms each: a green at 14, ambers at 24 and 32, all red at 45, the red flash from 165 to 247.
- `ref_20` is the owner's manual; `pdftotext -layout` in Git Bash reads it. Pods on p. 2-12, shift row on p. 5-26.
- Not from the pre-build: `hooded_pod_170`, `crackle_black_paint`, `dash_top_leatherette` (all rejected at 1:1).

## Commands

Run each through its lane (shared rules).

```
cargo run --release -p asset-forge -- --masters z_nismo_sport build --set z_nismo_sport
cargo test -p fh6-clusters z_nismo_sport
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster ZNismoSport --out D:\FH6\dashes\z_nismo_sport\renders\<date>_<label>
```

## Gaps

- The shared shift lights have no slanted cell (`PodShape` has pill, rectangle, jewel, diamond): draw it in the dash, or ask the coordinator.
- The hero library has no hooded shell and no grained plastic: the recipe's own `visor()` and `satin()` stand in.
- No screen swatch: a smoked cover glass over a fine pixel grid. `SynthwaveOutrun` needs the same kind of tile for its tube.
- How the pods are lit at night is not known: no photo was found, on 2026-12-22 neither. On the 370Z their light follows the main meter's (MWI-24).
