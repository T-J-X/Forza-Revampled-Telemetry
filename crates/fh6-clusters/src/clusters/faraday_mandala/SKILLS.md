# FaradayMandala: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Limiter bounce | `instrument-motion` section 5, `fh6-visual-review` | The hold is built (v24). The tests cover bounces of 3, 5 and 8%. `preview-export --revs-motion` writes an engine that bounces by 3, 5 and 8% and in the top gear: run `visual-review flash` over it, in Strobe, Breath and Steady (`--limiter-style`) |
| Board r13 | `fh6-hmi-design-rules`, `optical-oled-physics-audit`, `fh6-visual-review` | Laboratory photograph, film still and board on one sheet at one scale. The metal on the board comes from the sum below, not from a brush |
| Panorama | `comfyui-hero-textures` | One soft panel in the dark; its place is in the Blender plan |
| Plate v23 | `film-grade-hardware`, `blender-hero-assets` | The Blender plan; the answers to FG1 to FG12 go into the Asset check row |
| The metal in code | `rust-best-practices`, `instrument-motion`, `optical-oled-physics-audit` | `mod.rs`, `metal.rs`, `physics.rs`, `hardware.rs`, `tests.rs`, `light_tests.rs`: the rows marked v26 |
| Gate on the final head | `fh6-visual-review`, `driver-glance-and-motion-audit`, `superpowers:verification-before-completion` | Every number points at its log, and the head stands still after the READY |
| Panel | the seats' own skills, named in the briefs | Run by Orchestrator · Abstract; the build chat only answers |
| Merge | `rust-review`, `superpowers:finishing-a-development-branch` | Root `AGENTS.md` rule 16; keep `main`'s `CATALOG.md` and these pages |

## r14B rod check

Use matched 3840 × 2160 cockpit frames over black, scale limit 8,700 rpm, shift 8,439. The v27 dish centre is (1920,1825), 10 px above the anchor. Repeat the 32 px square probes from [27 December](HISTORY.md) at idle, cruise and 8,680 rpm held, strobe dark and lit. At 960 × 540 average linear light in 4 × 4 blocks, blur at σ1.5, then take p05 and p95. Record the coordinates of both and identify whether they land on the rod, the ground or the white arc.

For diagnosis, sample each rod along R250.75, then the inward and outward ground at the same angles. Keep ticks, print and the white arc at R227.4 separate. In v27 the strobe covers the last 8.5° with a 6° mask extension for the tip. Compare the same points across housing, spill, glass, tint, print and full draws. Report both the box contrast and the ground samples. The 3:1 gate stands. Check the .20 static limit on native pixels across the stills and motion sequence with `visual-review static`.

## Count the net

This number says whether the metal looks like the photograph. On the 4K render take the ring from 125 to 196 px round (1920, 1835). Lit is each pixel over a fifth of the ring's 99th percentile, in linear luminance. Join lit pixels over all eight neighbours (`scipy.ndimage.label`), and divide the largest piece by all lit pixels.

| Picture, hexagons | Largest piece | Pieces |
|---|---|---|
| Laboratory photograph, `kudrolli_gollub_1996_p06.png`, Fig. 1a, 150 to 220 px round (557, 430), blurred by 1.2 px, in its own grey values | 0.60; up to 0.83 with a blur of 2 px or a wider ring | 230; down to 121 |
| Cruise render of `6da2adaa` | 0.02 | 109 |
| Cruise render of v26 | 0.91 | 73 |
| Computed: ring at 10 degrees, base 0.04, 0.35 or 0.6 | 0.02 | 107 to 113 |
| Computed: ring at 5 degrees, base 0.04 | 0.08 | 151 |
| Computed: ring at 5 degrees, base 0.35 | 0.88 | 78 |
| Computed: board r13, lamp overhead and ring at 4 degrees, soft 3, at 10, 42 and 100% throttle | 0.90, 0.92, 0.93 | |

The sum is the slope of the six waves put into the formula of `RingLight::radiance_toward`; it takes seconds on the CPU; `light_tests.rs` does it in the build. Squares never join: in Fig. 1b too they are separate marks in a grid. The twelve-fold weave breaks into fine lines above 70% throttle.

## Blender plan

Recipe `tools/asset-forge/src/recipes/faraday_mandala.rs` on the branch: Cycles at 384 samples, double size, three light keys, exposure held low by a rig at 0.35 power. Plate v23 and the brim are rendered (2026-12-22, 15:41 UTC); the plate before them, v22b, passed Tools · Asset check. The rows run from the table up; the status is measured on plate v23.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Channel under the band, R 217 to 240 | gunmetal: `mat::spun` floor, `mat::matte` walls, as one `Part::lathe` | dark; lip and band shade its floor | turning marks | built, a lathe with three faint turned rings | a groove with a floor, not a line |
| Light band, R 222 to 238 | black-and-white acrylic, smooth satin: `mat::piano_black()` with `coat_rough` near 0.2 on the same `Part::ring` | none of its own, the code lights it; rounded edges carry the lip's light | none: `texture`, `bump` and the etch of seed 73527 go | built; median 0.0028 unlit, no texture | no speckle at 3x; the unlit part no brighter than the lip's dark side |
| Chrome lip, R 203 to 216 | chrome: a rolled inner edge for the metal to meet, a narrow spun land, a rolled outer edge; `Part::lathe` with a crowned `Profile` (`polished_bezel` in `hero/smoke.rs` has one), one material per band. `BezelSpec::ring` cuts 45 degrees, which mirrors an empty horizon | the four soft panels of `film-grade-hardware` step 3; `PLATE_SKY` down, because it greys the land | turning marks on the land | built; its brightest 10 degrees are 7.1 to 7.3 times the darkest | 7 times, by a darker dark side, not by more light |
| Brim of the still middle, R 94 to 97 | the lip's chrome, one polished roll | one glint on the key's side, by a facet that falls outwards | none | built, a plate of its own (`brim_scene`); glint 0.27, the rest 0.023 | the waves end on it, and the gear outshines it |
| Two necks | bead-blasted gunmetal (`blasted()`): beside the brushed pods the finish alone tells the two apart | the lip's shade falls on them; a dark joint at the dish, 3 px | none; brushed necks beside brushed pods read as one piece | built; 4.7 to 6.3 times from the lit top to the dark foot | the joint is one thin dark line |
| Two pods | gunmetal, crowned 4 px over the outer 30 px, as a `Part::mesh`: `Part::extrude` has only a flat top | one `Light::strip` at 70 to 85 degrees, whose band crosses the face | grain across the pod | built, crowned, with a bright cut edge all round; the faces change 2.5 to 4.4 times from p5 to p95 | 2.3 to 3.5 times, as on the film's housing |
| Windows in the pods | black glass with an anti-reflection coat, `mat::piano_black()` with `spec` 0.06, in a polished gunmetal bezel | one narrow strip that ends on the glass | none | built; the strip shows | digits stand on it at full contrast |
| What the metal mirrors | the dash's ComfyUI asset (the shared rules, section 2, allow it): one lamp of milky glass with twelve dim lamps behind it, painted by SDXL over our own drawing (`restyle_patch`), then put into one map with our own fall-off | straight above the dish, full to 2 degrees, black from 13: only level metal shows it, so the crests join into a net | 512 px, the octahedral layout of `Environment::Map` | built, `lamp_head_env.png` | flat metal shows the lamp, every flank is black; the picture never draws the figure |
| The liquid metal | no plate: `OpticalGlass::metal(Conductor::mercury())` with `StandingWaves` and `RingLight`, live | the band's mirror image and the line at the wall | none, by the category's colour law | built, v26 | the net, by the count above |

## Motion plan

Constants from the branch's `mod.rs`, `metal.rs` and `physics.rs`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Wavelength | held rpm x cylinders | dispersion relation; a crest at the wall moves at most 1.6 lines a second, half of that with reduced flash; rests while the shift is held | kit, recomputed | built, v26 |
| Wave height | throttle | stands from 7%, falls from 5%; grows in 0.12 s, decays in 0.25 s; steepest tilt from the onset to full throttle: squares 6.5 to 10°, hexagons 7 to 10°, twelve-fold 7.5 to 9.5° | kit | built, v26 |
| Light of the waves | the waves' height and steepness, and the band's arc and colour | ring 4° off the axis, 5° wide, soft 3°, base 0.12 of the lit arc; lamp 0.15 at the zenith, gone 13° off it; both times height^2.8 and (tilt / full tilt)^1.4 to 2.6; 0.62 in the twelve-fold and 0.88 from the shift, the most at which the orange's crests keep their colour, so that the dish steps up with the arc on every brand (RL11) | `metal.rs`: `RingLight` and the lamp's picture in `Environment::Map` | built, v26 |
| Line at the wall | the band's arc and colour, on the same frame | reads the band's arc; luminance 0.34 beside the lit arc, 0.12 beside the rest | a closed ring at R 200, sigma 1.2 px | built, v26 |
| Mirrored lamp | lateral g, longitudinal g | azimuth from the shared `VirtualLight`; leans 0.02 rad per g up to 1.5 g, token spring `fluidSlosh` | `Environment::Map` turned by `OpticalGlass::aim`; `light` at 0 | built, v26 |
| Edge of the still middle | none | the waves run to the brim at R 94 | a black disc and the brim's plate | built, v26 |
| Gear change | gear | the waves turn into their negative in 0.08 s; the new pattern grows inward from 0.55 of the radius in 0.2 s behind a dark front. The numeral plays the shared entry (`HeroGear`) at 0.7 of its slide and growth, a tenth gear at 0.15, so it stays inside the brim (`entry_share`) | kit | built, v26 |
| Limiter look and cut | `limiter_held` | band white-hot and metal flat from the first limiter frame until 0.5 s after the last; a new gear ends both at once; no timer in the dash | kit | built, v24 |
| End strobe | `on_limiter`; as a breath or steady light, `limiter_held` | the band's last 9° on `Strobe::LIMITER` in the driver's `LimiterStyle`: 10 Hz, a 2 Hz breath that never goes dark, or steady | kit | built, v24 |
| Rpm digits | rpm | a band of 10 rpm in a pull and 100 from the shift point on (the surface 60); under power on the limiter they rest on the peak the arc holds, and a lift, an upshift or the end of the hold lets go on its frame (RL13, the note on rev figures) | text | built, 2026-12-22 |
| Resume after a gap of 0.09 s | host | every spring starts at its target, nothing replays | | built |

## Reuse

- On the branch: `draw_strobe` and `band_light` (a ring that carries shift and limiter with no lamps), `img::cap_highlights`, `Light::fixed`, `RingLight`'s `soft` and `base`. HopfFibration and HyperbolicTiles want the first one: move it to `common/` after the merge.
- On `main` since this dash asked for them: the standing-wave metal, `RingLight`, the packet's cylinder count.
- `HANDOVER.md`, "What sibling dashes must know": how to light a mirror metal without turning it grey.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters faraday_mandala
cargo test -p fh6-clusters --test dash_gates
cargo test -p fh6-clusters --test review_panel_gate
cargo run --release -p preview-export -- --cluster FaradayMandala
cargo run --release -p preview-export -- --cluster FaradayMandala --revs-motion
cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala
```

## Gaps

- LIBRARY GAP: `hero/` crowns a lathe, but not an outline such as a pod. Write that mesh in the recipe and name it in `HANDOVER.md`.
- WSL cannot run git in this worktree: write the goldens from a `git archive` of the head. Use the `root` user in WSL; the default user has no `cargo`, and the script then ends with 0 having done nothing. Never draw this dash alone: 4 to 13 pixels of each picture then come out one step off, and GitHub, which draws every dash in one run, says red (2026-12-22). Put one other dash before it, `-- abyssal_shear_bloom faraday_mandala --exact --test-threads=1`, and commit only this dash's pictures. After one dash or after all 23 before it the bytes are the same.
- The host sends no signal when the OSD closes, so a gear change can replay there (request 9 in `HANDOVER.md`).
