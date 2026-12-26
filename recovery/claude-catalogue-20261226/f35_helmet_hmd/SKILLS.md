# F35HelmetHmd: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Cloud tile | `comfyui-hero-textures` | Round 4, `_g` to `_j`, once the tile step is mended on `main`: periodic when made, no seam pass afterwards. Judge the form beside the MODIS day photo that Asset check named, the tone beside [NASA's moonlit deck](https://science.nasa.gov/earth/earth-observatory/marine-layer-clouds-off-the-california-coast-79758) |
| Deck band | `blender-hero-assets`; `film-grade-hardware` steps 1, 2 and the double size of step 7 | The layers below. In the request, FG1 is the band beside those two photos, FG12 says "in perspective on purpose", and the lines on rims, metal and stones get "no such part" |
| Drive laws | `instrument-motion`, `rust-testing` | `symbology.rs`, a file with no `Painter`; it may be written before the plates pass |
| Board r4 | `penpot` MCP on one writer, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | All of item 3 in [TASK.md](TASK.md) in one sitting, from the coordinates of `RESEARCH.md` 11.13 (on the branch), with the rulings of 2026-12-22 worked in before the seat is taken |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` is still the scaffold; one geometry table per view |
| Direction check | `automotive-hardware-parity`, `fh6-visual-review` | The measured page beside the render; then every finished Sci-Fi dash |
| Verify | `rust-testing`, `fh6-visual-review` | Both views; the colour-vision check matters less, the shape check more |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Run by orch-sci-fi |

## Blender plan

The dash has no hardware. The one rendered part is the picture under the lines. From back to front:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Sea in the gaps | black, gives no light back | none | none | comes with the deck | an open gap ends on `#000000` after the grade |
| Cloud tops | a cloud volume with real relief, greyscale; the code tints it with the stroke colour | a low moon from one side: bright flanks, soft shade on the next mound, torn edges, no outline | the ComfyUI tile as the height of the tops, 4096 px, one repeat every 9 km, turned 23 degrees, mixed with a second copy 2.7 times as large and turned 37 degrees the other way | in the recipe since `d046f1bc` (2026-12-22) as a ray-traced volume, in place of the flat glowing plane; not rendered | near mounds hide the gaps behind them; no repeat or line runs through it |
| Veil between the tops | thin grey cloud over about half of the dark area | the same moon, dimmer than the tops | the tile's middle greys | with the tile | mostly mid grey, not white heads on black |
| Far air | haze over 20 km, and an airglow of 0.10 within 0.6° of the limb (both in the recipe) | a soft, bumpy limb, not a ruled line | none | in the recipe | cells shrink towards the horizon; the glow stays below the line drawn over it |

- **Camera:** level, 700 m above the deck, 4096 x 1024 with the level line on row 288 and 36 px a degree, twice the page's 18; Cycles at 48 samples. The limb of the deck then lies 0.85° under the level line, 15 px on the page. The lowest row is 2 km away and seen 70° off straight down (computed). At that slant hardly a gap may show.
- **Grade:** the plan has the brightest cloud at 0.12, so that figures at full brightness keep 4.5:1 over it. Under a line it is at most a third of that line: 0.06 under a rung at 0.20.
- **Drawn live, never baked:** lines, glyphs, boxes, the horizon line and the logo. The soft edge of the window is baked into the deck's alpha and turns with it.
- **The tile comes first.** Rounds 1 to 3 made six. Asset check sent `f`, the nearest, back twice: on 2026-12-21 for its seams (the seam pass copied its centre into the edges, and two tiles side by side show a lattice), on 2026-12-22 for its form (hard balls with wide gaps).

## Motion plan

Marker, ladder, horizon and bank arc are one group with one place and one turn. The deck tilts and rises with it but does not go sideways. The boxes, the scale and the boresight cross stand still.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev line | raw rpm: 0 at the outer ends, then round the gear's box, the car's shift point at the last piece in the middle of its lower edge | light has no inertia: no spring | one line a side, strokes | proposal |
| Brackets to closed box, `SHIFT` | shift state | closed but for the last piece, and bright, on the frame it happens; the brief's 80 ms snap may only move the open corners, never delay the light | strokes | proposal |
| Limiter flash | `on_limiter` only | the last piece of the rev line, in the middle of the box's lower edge, a part of its own, dark until then: 10 Hz, lit on the first frame; 2 Hz breath with reduced flash; simply lit in Steady | strokes | ruled on 2026-12-22 ([AGENTS.md](AGENTS.md)), to build |
| Gear change | gear | digit cuts at once; brackets open 12 px and return in 120 ms | text, strokes | proposal |
| Speed box | speed | changes only past 0.6 of a unit | B612 Mono | proposal |
| Rpm box | rpm | steps of 50, with 100 rpm of play | B612 Mono | proposal |
| Group, sideways | `Signals::slip_deg`, which already has 80 ms of smoothing | 18 px per degree, held at ±256 px, which is 14.2°; no spring on top; times the marker's fade, so it stands in the middle at walking pace | one transform | proposal; the sign needs a real capture |
| Group, turn | roll x1; x2 to x4 is an option (`RESEARCH.md` D8) | the same 80 ms; it turns about the marker; the bank pointer goes to the side of the raised end and stops at the last tick | the same transform | level and still until a real capture |
| Horizon, rungs and deck, up and down | pitch x1 at 18 px a degree, not re-centred: on a 5° climb the `5` rung sits on the marker (`RESEARCH.md` 11.12, on the branch) | the same 80 ms | the same transform; the deck as an image | level and still until a real capture |
| Marker over the horizon | climb: vertical over forward speed, at the ladder's gain | the same 80 ms; no climb is 0 px, so the marker sits on the horizon | strokes | 0 until a real capture |
| Marker, shown or not | speed | hidden below 5 m/s, 120 ms fade | strokes | proposal |
| Dashed line to the centre | the held marker | parallel to the horizon: the T-45 places its caged marker on such a line ([manual P-1259, page 4-4](https://navyflightmanuals.tpub.com/P-1259/Hud-Navigation-Symbology-85.htm)) | short lines | proposal |
| Caret at the wing | long G | 40 px per G, up to 1.5 G; above the wing while the car gains speed | strokes | proposal |
| G and its highest value | lateral and long G | one decimal; `Signals` already smooths G by 60 ms, so hold the digit with `Hysteresis` (0.06) in place of the 150 ms median that `RESEARCH.md` proposed; the highest value ignores a jump over 3 G in one frame | B612 Mono | proposal |

A HUD's figures step; they do not roll. At rest nothing moves.

**Why one filter:** a marker that lags its ladder leaves the horizon on every bump. For the size of it: NASA's test display smoothed its angle of attack by 40 ms, to keep noise off the display (reference 13, page 4, equation 5).

**Tests for `symbology.rs`,** at 60, 120 and 144 Hz: with no climb the marker's centre lies on the horizon for every slip to ±18° and roll to ±20°; a held marker keeps its height over the horizon; the pointer stands on the raised side; 1° of pitch moves the rungs by the px that their print promises; every line ends 9 px clear of every figure; below 5 m/s the group rests in the middle.

## Reuse

- `fh6_kit`: lines are `Painter::fill` with `Shape::line`, boxes `Painter::stroke`; the group is `Painter::save`, `transform`, `rotate_about`, `restore`; the window `Painter::clip`; the deck an `ImagePaint` with a `tint`; also `TickRing`, `StrobeClock`, `Hysteresis`, `Smoothed`.
- The bell of a line: 5 px at 30%, then 3 px at full. `Painter::glow` with a `sigma` near 1 does the same for glyphs; the brief's halo reaches 6 px, twice the width of the 3 px line.
- `common`: `HeroGear`, `ShiftLights::update_split` for the states, `gball::felt_force`, `label::logo_zone`.
- Slip: `Signals::slip_deg`. It comes from `FH6TelemetryData::car_slip_angle_rad`, which fades out between 3 and 1 m/s.
- Not used on purpose: `adas_road` (TeslaAdas), `bezel`, `glass_plate`, `needle_dial`.

## Commands

Builds, tests and clippy run on GitHub first: push, and `gh-check.sh` fetches the exe (root [SKILLS.md](../../../../../SKILLS.md), section 5). With a fetched `asset-forge.exe` the first two lines start at `--masters`. What stays on the PC goes through its lane (shared rules). The last line records a drive in the real game.

```
cargo run --release -p asset-forge -- --masters f35_helmet_hmd build --set f35_helmet_hmd --only cloud_deck
cargo run --release -p asset-forge -- --masters f35_helmet_hmd build --set f35_helmet_hmd --only deck_band
cargo test -p fh6-clusters f35_helmet_hmd
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster F35HelmetHmd --out D:\FH6\dashes\f35_helmet_hmd\renders\<date>_<label>
cargo run --release -p fh6-app --bin FH6_WheelDash -- --capture-packets <folder>
```

## Gaps

- asset-forge's shared seam pass draws a lattice on organic tiles. The chat's recipe has a private fix (a periodic layout, then a periodic-plus-smooth split by FFT) that other cloud, rock or fluid tiles could use.
- KIT GAP: nothing cuts a line clear of a figure. Write it in `symbology.rs` with keep-out boxes; any dash with lines behind figures could use it.
- KIT GAP: no dashed line, so each dash is its own `Shape::line`; and `Painter::clip` has a hard edge, so a line fades at the window by its own paint.
- No packet from the game shows pitch, roll, heading or vertical speed yet, so half of the motion above is untested.
