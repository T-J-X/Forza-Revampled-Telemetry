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

Recipe `z_nismo_sport.rs` on the branch: Cycles at 128 samples, seed 5701, three light keys (`l110`, `l135`, `l160`), highlights rolled off to 0.33. v5 passed Asset check on 2026-12-16. v5.1 (17:58 UTC) has not been checked; do not send it, its hood hides the print.

**The pod, measured on ref_01 at 5x (2026-12-22).** R is the outer radius of the pod's ring. At R = 78 px the hood's top stands at y 1517, just inside the envelope.
- Satin ring 1.00 to 0.82 R, black groove to 0.80, step to 0.68, the face inside it. Scale arc 0.585, ticks 0.10 and 0.06 long, numerals 0.10 high, names 0.07. Hub dome 0.21, which is 0.31 of the face. Needle 0.57, tail 0.21, width 0.05.
- Hood: front edge 0.88 R above the centre at noon, crown out to 1.13 R, ends at 9:30 and 2:35. Pod centres 2.62 R apart: 204 px, where R4 has 175 and leaves 3 px between the housings.

**The screen, measured on ref_15 and ref_19.** D is the radius of the dark disc, 160 px on R5.
- Ring light brightest at the disc's edge, half as bright 0.03 D further out, gone at 1.12 D; closed on the car, weakest at 6 o'clock. About eight grooves from 0.98 to 0.83 D. Long ticks 0.12 by 0.036 D, numerals 0.135 D high. Emblem 0.33 D wide (R4: 0.82). Needle 0.30 to 0.95 D.
- Row 1.82 D wide, 0.10 D clear of the disc, with three dim mirror rows under it. The car's cells are 0.036 D high; ours may be thicker for the glance, but not R4's 0.13.

Three causes of the flat look are in the recipe: one key light and nothing else bright to mirror; a thin bead of dark plastic for a ring; and `TILT_DEG` 14, which pulls the hood's edge 21 px down (88 x sin 14). On ref_01 the ring is a circle, so its face points at the camera: tilt 0 to 3. Use the hero library: four large soft lights round the pods at 30 degrees, `sc.rig.exposure = -3.0`, then a soft knee with `img::cap_highlights` (commit `2e3b1a14`, not on `main`): from 0.12 to 0.35, for the pods' ring up to 0.75. All still parts go in one scene, so the hood shades the ring. Proofs at 48 samples beside the photo first, finals at 256.

From the back to the front:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Dash top | moulded soft skin with the pods sunk into it, `Part::mesh` | falls to black at both ends, a dark gap round each pod | leather grain of 3 to 5 px (ref_12): a ComfyUI plate in `mat::leather` | a flat bar under the pods | the pods stand in it, not on a shelf |
| Pod body | black tube behind the ring, `mat::matte` | a black crescent on each side below the hood's ends | none | not visible on v5.1 | the ring has a body behind it |
| Pod faces | matt black print base; the kit draws the print | the hood's shade over the upper half | `face_grain.png`, multiplied at 0.88 to 1 | passed Asset check | no pattern, only a matt surface |
| Hub | matte black dome, `Part::dome`: 0.31 of the face, 33 px at R = 78 | a small soft light at the upper left | none | v5.1 rendered at 20 px, too small | the needle runs over it |
| Pod needles | orange painted bar, square ends, a tail, `Part::extrude` with a small bevel | a lit top, a darker side, a dull red reflection on the wall past the tip | none | not made; flat lines on the board | two tones along the bar at 3x |
| Lenses | flat clear glass, seated in the step | one pale band on the upper face | none | `pod_crystal_170` from the pre-build, to be scaled to the smaller face | a reflection, not a grey veil |
| Step | dark satin plastic, `Part::lathe` | one thin light on its outer lip | the stipple, seed 5703 | missing | a second ring at 3x, with the black groove outside it |
| Outer ring | dark satin metal, a funnel that slopes in, `Part::lathe`: proof `mat::machined_alu` at roughness 0.36 in its own colour and in [0.16, 0.165, 0.175], keep the one that matches | brightest opposite the key, up to 0.75 through the knee; black under the hood | its bead grain; the photo shows no turning lines | thin and nearly black; the real ring is the brightest part of the pod | the ring reads as its own part at 960 x 540 |
| Hoods | moulded black shell with a thick curled lip, ends near 2:35 and 9:30, `Part::mesh` from 1.13 R at the back to 0.88 R at the lip | a broad sheen along the crown, the inner face falls to black, a shadow on the face below | the passed stipple; try the dash top's leather grain beside it, as ref_12 shows | v5.1 rendered. The lip hangs 45 px above the pod's centre, so it covers the ticks printed at 56 px | the whole scale is clear of the hood, as on reference 01 |
| Ring and grooves (screen) | one plate, tinted in code: the ring full of light with fine radial hairs, the dark grooved band | brightest at the ring's inner edge | the grooves | flat maroon and a flat pink line on the board | grooves visible at 1:1, no moiré |
| Flare and floor (screen) | hot white core, pink to dark red; its line runs on past the ring; rendered without the emblem | the floor under it catches the light | none | a dim smear on the board | another car's logo can stand in it |
| Emblem (screen) | the driven car's logo, drawn live in the chrome of the car's Z: polished black with a bright edge. No badge goes into a plate (Lead · Design, 2026-12-22) | the flare behind it, its shadow on the floor | none | a flat grey Z on the board, 2.5 times too wide | reads as a rendered screen graphic, as on reference 15 |

## Motion plan

No code yet: every row is a proposal from the brief, the tokens, the sources named or [instrument-motion](../../../../../.claude/skills/instrument-motion/SKILL.md).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach needle | rpm | the token `needle` spring (0.070 s, 0.75) with feed-forward, none for 0.15 s after a gear change; it never passes the data | `Spring::update_tracking`; `Shape::needle` set on the 0.30 D circle, no tail, widest at its end at 0.95 D | proposal |
| Tach needle on the limiter | the bouncing rpm | rests on the peak: a drop under 200 rpm is held 0.1 s, then sinks at 400 rpm/s (`porsche_analog/readout.rs`) | kit | proposal |
| Groove light and ring fill | rpm | end exactly at the needle, no spring of their own | kit: white in the grooves (ref_19), pink in the ring | R4 fills a maroon band; R5 |
| Shift row | rpm against `shift_rpm` | on the car the pairs light about 2,400, 1,800, 1,200 and 600 rpm early (manual p. 5-26); ours at 0.66, 0.74, 0.83 and 0.91 of `shift_rpm`, full on that frame, off 120 rpm under with a 25 ms decay | slanted cells, mirrored at the centre | R5 |
| Shift | `shift_rpm`, not with `no_shift_cue` | the whole row red and steady on the frame the needle reaches noon | the same cells | R4 turns red 500 rpm late |
| Limiter | `on_limiter` | 10 Hz, white-hot, on a core of about 30 px so that core and glow stay in 42; the red cell itself is 64 px on R4. The other cells stay red | the core of the red cell: `Strobe` on a `StrobeClock`, so that it starts lit | item 1 |
| Pod needles | boost, power, the larger of the two G values | the brief wants the `needle` spring; keep it between its last place and the data, because the bare spring passes a step by 2.8%. A meter stepper does not overshoot and runs at about 600 degrees/s at most ([Switec X25 sheet](https://e2e.ti.com/cfs-file/__key/communityserver-discussions-components-files/38/X25_5F00_xxx_5F00_03_5F00_SP_5F00_E_2800_1_2900_.pdf)): cap it there | sprite with 8 lights round it, cross-faded by turn: `Painter::image` under `rotate_about` | proposal; that the car uses such a stepper is our reading |
| G pod's end stops | acceleration | clamp at the printed ends before the spring, so that a crash does not slam past them | sprite | proposal |
| Pod light | lateral G | crossfade of the three keys on the shared virtual light; the ring's bright side stays opposite the key | image blend | proposal |
| Start-up | first `race_on` | the pod needles sweep up in 0.40 s and back in 0.40 s, never under the live value, cut off above 1 km/h. The token's 0.35 s would be faster than the stepper over 230 degrees. The 370Z's pods sweep so ([service manual](https://zcca.org/wp-content/uploads/2025/10/MWI.pdf), MWI-26); the RZ34's timing is not recorded. The NISMO's red flash comes as a fade | kit, sprite | open |

## Reuse

- `common::needle_dial::DialScale` with `DialMode::Track` for the tach's angles: 0 at 123.75 degrees from noon for a full scale of 8,000 and a shift at 7,000. R4 drew 135.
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
