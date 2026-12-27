# SapphireMystery: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v1r7 | `fh6-hmi-design-rules`, `optical-oled-physics-audit`, then the `penpot` MCP on one writer | Draft it as SVG with `visual-review render-svg`, read it with `visual-review glance` (both CPU, no seat), then draw it once in Penpot |
| Kit study | `rust-best-practices`; `docs/specs/optics.md` sections 4 and 7 | Stone and lit rim in one test and one GPU run |
| ComfyUI | `comfyui-hero-textures` | One asset: the studio panorama that the stone, the disc's edge and the hand mirror. No texture (Lead · Design, 2026-12-22) |
| Blender | `film-grade-hardware`, `blender-hero-assets` | The whole hand in three light keys, and the dots, in one scene |
| Code | `rust-best-practices`, `instrument-motion` | Scale, hand, wake, dots, stone, rim |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the hand without a face behind it; the wake at 60, 120 and 144 Hz |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-liquid-glass; ApertureNine beside it |

## Blender plan

The parts stand in the order of their layers, from the driver's eye back. The kit draws those marked live; the dots and the whole hand are modelled, the hand in three light keys (Lead · Design, 2026-12-22). The hand's widths are shares of its length, 240 px.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Stone, live; it stands still | clear sapphire dome, 63 px high, 0 px at its edge | one small sharp glint 75 px from its centre, up and left, that ends on the stone; dark only in the last pixel or two | none, ever | kit study to do | beside `06-white-ceramic-G05692.png` for the glint |
| Gear on the stone's flat back, live | white figure, Saira Condensed 700, cap 165 | no fringe, no outline | none | kit study to do | reads as cap 190 through the stone |
| Hand, top face | flat steel, satin with no grain direction, neutral in the render and tinted by the kit to the palette's colour, as a blued hand is; 6.5 % of its length wide at 15 %, 8 % half way, 9.4 % at 88 %, then the point | one even tone, 0.44 to 0.50, from the stone to the tip, the same in all three light keys. It comes from the rig's overhead sky, so it does not change as the hand turns | none: a brushed grain would change tone as the hand turns | thin and tapered the wrong way on v1r6; not modelled | beside `14_worldtempus_2013_1.jpg` |
| Hand, bevels, in the same sprite | the same steel, polished, 2 to 3 px wide along both sides and the point, cut at 43° | they mirror the studio's horizon ring, brightest on the side towards the light. Proposal for the three keys: the light as it falls on the hand at 7:30, at 10:30 and at 1:30 | none | not modelled | no bevel goes dark between two keys; a thin line that changes along the hand, not an outline of one tone; `15_cle_mysterious_hour_4.jpg` |
| Hand, root under the stone | the same hand, unbroken, with a round end at the pivot | it darkens evenly from the stone's edge to 0.07 behind the gear, so that a gear at 17.2:1 on black keeps 7:1 | none | v1r6 stops it at r 112 | no gap, no step, no black core |
| Disc edge, live; it turns with the hand | clear sapphire, bevel of 2 to 4 px; 360 teeth, 4.5 px apart, 3.3 px high | below the limiter a crescent about 48 px long at the light; the teeth show only on the limiter, and as a smooth line in the compact | none: no dust, no scratch | to build | visible for a moment in a turn, else nothing |
| Lume dots (`lume_index_24_off`, `lume_index_24_on`) | domed paint, a 24 px sprite drawn at 16 px, day colour `#E3EBC4`; mean luminance 0.17 to 0.20, or it misses 2.5:1 or the cap | a soft shadow side and a small sheen, so each is a drop of paint | none | recipe written, not rendered | a raised drop, not a flat disc |
| Housing behind it all | black, `#000000`, with no edge | no shadow and no mirror image of the hand: nothing lies behind a mystery hand | none | not drawn yet | the disc cannot be found on it |

## Motion plan

No dash code exists yet, so every constant below is a proposal from the design tokens, `RESEARCH.md` or `instrument-motion`. The scale has two rates, in degrees clockwise from 3 o'clock: `135 + 135 x (rpm - idle) / (shift - idle)` up to the shift point, then `270 + 45 x (rpm - shift) / (limiter - shift)`, held at 315. Dots count from 1 at idle; the 28th is the shift point, the 37th the limiter.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Hand | rpm with its rate | the spring runs on rpm and the scale comes after it, because the slope jumps at 12: with 500 rpm from shift to limiter, 6,000 rpm/s is 2.2° a frame below 12 and 9° above. Token needle spring, 0.070 s at 0.75, with feed-forward; no lead for 0.15 s after a gear change; never past the live value | the sprite, turned | to build |
| Bevels of the hand | its angle against the light | the long bevel towards the light is the brighter; the two change places when the hand points at it, at 10:30 at rest, up to 25° earlier or later with G | the two nearest of the three light keys, cross-faded | to build |
| Hand on the limiter | bouncing rpm | rest on the peak while it drops less than 200 rpm for 0.1 s, then sink at 400 rpm/s | hand only | to build |
| Wake | the dots the hand passes | charge every dot between the last angle and this one: with shift and limiter 1.5 % apart that is all ten above 12 in a frame or two. Fade x 0.959 a frame at 60 Hz (400 ms), computed from the frame time; ends on 0 below 1e-4 | sprite tint, array of 37 | to build |
| Dot layers | lateral G | 0, 2 and 4 px, critically damped at 12 rad/s; the 1st, 28th and 37th on the still layer | sprite offset | to build |
| Crescent and glints | lateral G | `VirtualLight`: 25° at 1.5 g, critically damped, 0.150 s; they never turn with the hand | light angle of the glass | to build |
| Gear change | gear | `HeroGear`, and the stone's power eases 1.15 to 1 and back over 180 ms | `OpticalGlass` profile | to build |
| Disc rim | `limiter_held` | lit on its exact frame, steady; the kit's `limiter_held` keeps it 0.5 s after the last limiter frame and ends it at once on an upshift (note to RL13, 2026-12-22). The teeth stand still while lit: turning teeth change all round the dial, against the 42 px box of the flash rule | 360 teeth as `Shape::Ticks`; in the compact a smooth line, `OpticalGlass::ring` with a `RingLight` on a black map ([TASK.md](TASK.md), item 1) | to build |
| Shift dots, flash of the last dot | `shift_rpm`, `on_limiter` | on the exact frame; the 37th dot at 10 Hz (`StrobeClock`), a 2 Hz breath with reduced flash | sprite tint | to build |
| G dot | lateral and braking G | the token spring 0.168 s at 0.9 | kit | to build |
| Start-up | the first race start it sees | the stone grows in over 200 ms (`materialize`) and the disc stays hidden; the hand sweeps up in 0.35 s and back in 0.30 s and charges each dot; gear and speed are live from the first frame | kit | to build |
| After a gap of 0.09 s or more | the dash was hidden | everything stands on the live value at once | none | to build |

## Reuse

- `fh6_kit::OpticalGlass` with `Profile::magnifier` for the stone, `OpticalGlass::ring` only for the compact's smooth rim. In `Rig::hero`'s studio a polished flat face mirrors black, as every face tilted under 22° does, so only the bevels are polished and the top is satin.
- `Shape::Ticks` with `TickRing::new(.., 360).minor(3.3, 2.2)`: its sweep runs from the first tooth to the last, so it is 359°.
- `fh6_kit::optics::contact_image_radius` gives where the stone shows a point: use it to draw the hand under the stone on the board.
- Copy with their tests, both are private: `LimiterHold` ([porsche_analog/readout.rs](../porsche_analog/readout.rs)) and `light_weights` ([porsche_analog/hardware.rs](../porsche_analog/hardware.rs)), which blends three light keys.
- The two-rate scale is written here, in the module: no dash has one, and `common`'s own dial scale lets the hand cross the speed. `Signals` keeps `shift_rpm` at or under 0.985 of `limiter_rpm`, so the upper part never closes.
- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `LogoZone`; `fh6_kit::StrobeClock`; `common::gball` without its ring.
- The hero library's `Rig::hero`, `Part::mesh` for the hand, `Part::dome` for the dots, `mat::lume`, and `mat::polished` with `.rough` raised for the satin top. Not `mat::brushed` (it has a grain), and not PaganiHorologerie's steel matcap (`RESEARCH.md` section 0).
- A hanging charm fits this dash: `D:\FH6\orchestrators\reviewers\charm\FIT-LIST.md`, sapphire drop or titanium piston.

## Commands

Run each through its lane (shared rules). The first two need none; the zones fit a 3840 x 2160 draft with the disc's centre at (1920, 1815).

```
"%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe" render-svg <draft>.svg --guide --out <folder>
"%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe" glance <draft>.png --zone gear:1805,1700,230,230:7 --zone dots:1600,1755,80,120:2.5 --out <folder>
cargo test -p fh6-clusters sapphire_mystery
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters sapphire_mystery build --set sapphire_mystery
cargo run --release -p preview-export -- --cluster SapphireMystery --out D:\FH6\dashes\sapphire_mystery\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SapphireMystery\sequence --frames 30-41
```

## Gaps

- No tool renders one `OpticalGlass` over a chosen figure for a board, and all six boards of this wave need it. Until there is one, the study is a test in this folder that copies the `render` helper of `crates/fh6-kit/tests/glass_gpu.rs`; with `FH6_KIT_DUMP` set to a folder it saves PNGs.
- `OpticalGlass` has no anti-reflection coating. A drawn face would dim the game by about 9 of 255, so only the disc's edge is drawn (TASK.md, item 1).
- The rim light may need no studio map: try the kit's `RingLight` in the study first (`RESEARCH.md` section 0).
- The 0.5 s hold is the kit's `limiter_held`, never a timer of this dash. It is on `main` since 2026-12-22.
- The recipe `tools/asset-forge/src/recipes/sapphire_mystery.rs` is a stub.
