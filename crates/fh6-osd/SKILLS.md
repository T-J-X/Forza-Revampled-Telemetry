# OSD: how to work on it

The skill table of the root [SKILLS.md](../../SKILLS.md) applies. This file holds what is special to the OSD: skills by step, the real state of its pictures and its motion, the numbers to design with, what to reuse, and the commands. The rules are in [AGENTS.md](AGENTS.md), the work is in [TASK.md](TASK.md).

## Skills by step

| Step | Load | Special to the OSD |
|---|---|---|
| 1. Research | `game-ui-ux`, `tvos` (user skills on this PC) | Read `D:\FH6\osd\references\RESEARCH.md` first. The A, B, X, Y lock overrides any advice on a confirm button |
| 2. Board | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate` | Penpot page `09 · OSD next`, with a seat from `gpu-lock take --lane penpot`. Refine it in several passes until it reads as finished. Then ask Lead · Design: a request file in `D:\FH6\orchestrators\reviewers\requests\` and a row in `mail\lead-design.md` |
| 3. Textures, 4. Blender | `comfyui-hero-textures`, `blender-hero-assets`, [film-grade-hardware](../../.claude/skills/film-grade-hardware/SKILL.md) | Only the driving position uses them today. Tools · Asset check passes a new render before a board or code uses it |
| 5. Motion | [instrument-motion](../../.claude/skills/instrument-motion/SKILL.md), `driver-glance-and-motion-audit` | Springs come from the tokens. A new stretch, light or colour change turns off with the Breath and Steady limiter styles (`LimiterStyle::reduced_flash`), as the built ones do |
| 6. Code | `rust-best-practices`, `rust-skills`, `rust-testing` | New rows go in `model.rs`, holds and repeats in `hold.rs`, new motion in `anim.rs`, drawing in `draw.rs`. A hold or a repeat gets a unit test with the clock passed in |
| 7. Review | `fh6-visual-review`, the agent `cold-reviewer`, `design:design-critique`, `design:accessibility-review`, `optical-oled-physics-audit` | Each once per round, on 1:1 tiles, over black and over the game picture in `D:\FH6\osd\standin\` |
| 8. Merge | Root AGENTS.md rule 16 | Push on the coordinator's word, in the order of `D:\FH6\orchestrators\MERGE-ORDER.md`. The OSD has no goldens of its own. The dashes' goldens run on GitHub, or twice on lavapipe in WSL ([docs/goldens.md](../../docs/goldens.md)), then the P6 post |

## Blender and textures

The driving position on the camera rows is the only rendered hardware (built 2026-11-28; Cycles, 256 samples, 2200 px per metre filtered to 550). Everything else is drawn live by the kit. Status is what the renders of 2026-12-16 show at 1:1; crops are in `D:\FH6\osd\batch3\branch\osd\`, controls in `D:\FH6\osd\batch3\main-c65517af\osd\`.

| Part | Material and finish | Light and edge | Texture | Status | Macro crop |
|---|---|---|---|---|---|
| Seat | Carbon shell, quilted alcantara centre, leather bolsters | Low-key studio; a second layer lit only at the rim, tinted with the accent | ComfyUI alcantara, 4096 px | Built. The bolsters read as smooth black plastic; the quilting is faint and the carbon weave hardly shows | `12_fit_seat_height_drive.png` |
| Wheel and column | Alcantara rim, carbon spokes | The same two layers | The same alcantara | Built. Reads as a plain matte tube; no stitching or weave shows | `13_fit_wheel_offset_drive.png` |
| Dash cutaway | Satin black, the cut a lighter satin | Studio light only | None | Built. A plain block with no instrument hood | `06_fit_fov_drive.png` |
| Eye, default ring, field-of-view fan, legend | Flat kit shapes | The accent on the focused part | None | Flat by design. The legend is a 26 px cap, under the 34 px floor | The same three |
| Tab bar, hint bar, focused row, focused key, notice | Clear `OpticalGlass`, live | The LiquidGlass studio, `assets/clusters/liquid_glass/studio_env.png` | None | Built. Reads flat over black, where it has nothing to bend (audit W8, W9). In the game it is the same: Glass refraction is off by default, and its capture covers only the cluster's area | `09_controls.png` |
| Slider, switch; keyboard keys, hold bar | A thin line with a white dot, a phone-style pill; outlined boxes, a plain bar | A glow on the slider's knob while the value changes; the focused key is a lit accent face under a glass cap | None | Flat. Round 1 proposed the LiquidGlass rod and cabochons (audit W11); no code | `09_controls.png`, `10_keyboard.png`, `11_remap.png` |
| Button hints, Gearbox row | Drawn glyphs and rings | Ink only | None | Built in batch 2, no art files | `27_controls_gearbox.png` |

## Motion

All live. The springs are the tokens' `fast`, `default` and `expressive` (`data/design_tokens.json`, `motion.springs`), held in `anim.rs`.

| Movement | Driven by | Model and constants | Status |
|---|---|---|---|
| Open | The held button | The glass grows from nothing in 200 ms, the column slides 64 px, the dash glides to x 1190 on `default`. Closing takes one frame | Built |
| Held slider | D-pad left, right, held | Speed climbs smoothly from 10 steps a second to 45 % of the range a second in 0.6 s (`hold.rs`); stands 0.3 s on its default mark when it comes to it | Built (#218) |
| Focused row; tab underline; keyboard focus | D-pad; LB, RB | Leading edge on `fast`, trailing edge on `expressive`, so the light stretches and settles, on the keyboard on all four edges of the glass cap. The rows scroll on `default` and crossfade in 150 ms from tab to tab | Built |
| Change light; breathing light | A new value; the live dash's revs | `default`, held 0.18 s after the last step; luminance 0.15 to 0.19 on `default`, turning to the shift colour at the shift point, held 0.25 s, but never on the Limiter light row | Built; the breathing as a prototype, TJX's answer is not on file |
| Glass highlights | The height of the focused row | The key light leans by up to 0.07 rad | Built |
| Driving position | Seat height, Wheel offset, field of view | Rendered layers moved 0.545 px per mm; the fan opens to the angle; the value lifts 300 px on `default` | Built |
| Live dash and thumbnails | The dyno | Six gears in 7.5 s; stays near the top of the revs while a revs row has focus | Built |
| Scroll bar; charm in its row | Scrolling; a new charm | Full for 1 s, then 45%; swings up to 0.35 rad on the change light | Built; no dash shows a charm yet |
| Hold bar; text cursor; notice, such as "Name saved" | The held new button; the open keyboard; the end of an action | Fills in 1 s; blinks 1.6 times a second, on for 55% of it, also with the Breath and Steady styles; shown for 2.2 s, on and off in one frame | Built, flat; built; static |
| Idle dim | 3 minutes without an allowed button | Falls at 0.9 a second to `OledDimmerMinAlpha`; an allowed button brings the light back in one frame | Built, in `fh6-core` |
| Held limiter | The Limiter light row has focus; Left or Right | `dyno.rs`: up in 0.9 s, on the limiter 1.6 s (16 whole flashes, ending in the dark half of the last), back in 0.5 s; a press shows the new light on the next frame; three rounds without a press, then the sweep | Built (#184) |
| Carousel step; slider knob, switch knob, number beside the dash; key press on the keyboard | D-pad left, right; a new value; RB | None: the name, the count and the three cards swap in one frame, the live dash follows in the next, and a picture that is missing after that; each knob and number jumps to its value; the key does not answer | Static |

## Numbers

Worked out on 2026-12-22 from the code at `9353666c` and the render `D:\FH6\osd\atlas\r26_fix\osd\26_cluster_card_long_names.png`. 1 px is 0.317 mm. Arc minutes = 2 x atan(cap in px x 0.317 / (2 x distance in mm)), in degrees, x 60. ISO 15008 recommends 20 and accepts 16 ([standards.md](../../.claude/skills/fh6-visual-review/references/standards.md)).

| Text | Cap | At 1 m | At 2.2 m | At 3 m | At 3 m, 130 % |
|---|---|---|---|---|---|
| Tabs, hints, help, headings, the driving position's legend | 34 px (48 px from ascender to descender) | 37 | 17 | 12 | 16 |
| Labels and values | 42 px | 46 | 21 | 15 | 20 |
| Focused row | 46 px | 50 | 23 | 17 | 22 |
| The value beside the dash | 84 px | 92 | 42 | 31 | 40 |

| Thing | Number today |
|---|---|
| Held D-pad (`hold.rs`, #218) | First repeat after 280 ms. Then a row or a key every 100 ms, a dash of the Cluster card or a typeface every 300 ms, a slider 45 % of its range a second. A slider goes from end to end in 2.3 to 3.0 s |
| Let go 250 ms after the middle | Every one of the 23 sliders stands at 62.5 % at most, at 60 and at 120 frames a second (a test in `nav.rs`). Before #218, 11 stood at the far end |
| The other choice rows, switches and actions | One press, one step; holding does nothing more |
| LB on the keyboard | One letter at once, then one every 100 ms from 400 ms on (`BACK_DELAY`) |
| Focus light | Front edge 90 % there after 92 ms, back edge after 153, the list's scroll after 129. Down a held list the front edge has come 93 % of the way to a row when the focus goes on (a test in `draw.rs` asks for 90) |
| Presses to the farthest row from a fresh start, which opens on the Cluster card | Cluster 5, or 6 with twelve rows; Fit 6 with a plate, 7 with the Dome; Colour 5, Type & logo 5, Camera 5, Controls 4. Tabs and rows wrap, so the first and last row of a tab are one press apart. TJX on the keyboard takes 17 |
| Eye angle at 1 m | From a value in the column to the live dash 44 degrees, from the large value above the dash 16, from the Cluster card to the header 45, so the card carries the name |
| Outer 5% | 192 px at the sides, 108 at top and bottom. Lit pixels start 192 px in on the left (header), 109 on the right (scroll bar), 178 at the top and 116 at the bottom |
| Opening | 400 ms of holding, up to 8 ms until the pad is read, 200 ms until the menu is fully lit |

## Reuse

- `clusters::liquid_glass`: `load_studio`, `studio_glass`, `aim_studio`. The OSD and that dash are one material. Its rod and cabochons are private drawing code (`draw_rev`, `draw_shift`), so sharing them is part of the flat-controls work.
- Kit: `Kit::set_underlay` (dims the game), `set_pools` (black behind text), `set_world_veil` (dims the captured game), `Painter::set_backdrops(false)` and `set_min_text_px` (thumbnails), `Spring`, `Tween`.
- What a dash offers: `catalog::shipped`, `housing::has_housing`, `weather::supported`, `common::charm`, `common::face_light::supported`. A new per-dash row follows Housing, Weather and Face light: a line in `rows`, one in `select_theme`, so that the list is read again when the dash changes, and a test over the whole catalogue.
- Seams: `CockpitFit`, `RevsBackend`, `KeyboardInjector`. A new backend needs no change in `draw.rs`.

## Commands

`gpu-lock` and `visual-review` are the shared copies in `%USERPROFILE%\Documents\Dash_Tools\bin\`. `T` is your thread's name. The lanes and build folders are in section 10 of [the shared dash rules](../fh6-clusters/src/clusters/AGENTS.md). Run the release build before the renders and the bench, so that nothing compiles while it holds the card. Since 2026-12-22 the tests, clippy and the workspace gate run on GitHub at every push of a `claude/**` branch (`.github/workflows/check.yml`), and a green run on the exact head counts. It also builds the release `preview-export` and `visual-review`; how to use it is in `D:\FH6\orchestrators\BUILDS-ON-GITHUB.md`. When GitHub cannot: `gpu-lock run --lane build --thread T --job "osd tests" -- cargo test -p fh6-osd`, and the same with `cargo clippy -p fh6-osd -p fh6-app -p preview-export --all-targets -- -D warnings`.

```
gpu-lock run --lane build --thread T --job "osd release build" -- cargo build --release -p preview-export -p fh6-app
gpu-lock run --lane light --thread T --job "kit render: osd states" --minutes 30 -- cargo run --release -p preview-export -- --osd --backdrop <game picture> --out D:\FH6\osd\renders\<date>_<label>
gpu-lock run --alone --thread T --job "osd bench" -- cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --open-osd --bench-seconds 12 --bench-out <report>.md --config <a copy of data\config.json>
visual-review tiles <state>.png --region 2276,424,1388,1312
visual-review glance <state>_over_game.png --zone help:X,Y,W,H
visual-review flash <out>\osd\sequence --scale 2
visual-review motion <out>\osd\sequence
gpu-lock run --thread T --job "osd assets" --minutes 60 -- cargo run --release -p asset-forge -- build --set osd
```

- `--backdrop` writes each state twice: `<state>.png` over black and `<state>_over_game.png`. Both are opaque, so `glance --over` refuses them. Until TJX's picture exists, the game picture is `D:\FH6\osd\standin\STAND-IN_cockpit_with_wheel_4k.png`.
- `--osd-state 30_revs_manual_shift` in place of `--osd` renders one state; `--no-timing`, `--car ORDINAL`, `--logo-zone Brand|Name|Both|TJX` and `--no-assets` also apply. Without `--car` and `--logo-zone` the live dash shows TJX's own logo, and Logo shows says so. The state names are in `tools/preview-export/src/osd.rs`.
- A live run draws on TJX's screen, so tell TJX first. The OSD saves its edits there, so always pass a copy of the config. Without `--bench-out` the bench overwrites `docs/perf/engine.md`.
- `--pad-script <file>` presses the buttons for you; its clock starts when the pad is made, before the app's shaders are built, which took 7 to 28 s ([TASK.md](TASK.md), item 14), so let the first press come at 45 s ([docs/perf/osd.md](../../docs/perf/osd.md)). The two scripts of the Cluster card, held and tapped, are in `D:\FH6\osd\bench\card-step-2026-12-22\` with the readers of their logs. The one script in the repo, `docs/handover-shots/phase9-osd-tour.pad` (2026-11-23), opens the OSD itself, so leave out `--open-osd`. Its steps no longer match the rows: the first step down now lands on Category, not on the carousel.
- The recipe and the ledger still print `--lane cloud`; leave it out (closed 2026-12-08). `--masters osd` copies to `D:\FH6\shared\osd\masters\`; move the files to the OSD's own `D:\FH6\osd\masters\`.
- In Penpot, look shapes up through `currentPage`; `findShapeById` hangs the plugin.
