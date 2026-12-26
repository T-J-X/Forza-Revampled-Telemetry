# AuroraVeil: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| A change to the board | `fh6-hmi-design-rules`, `fh6-visual-review` | r2.1's scripts draw a state on the CPU in seconds. Measure print with 12 px of ground round each word, as Lead · Design does |
| Night sky | `comfyui-hero-textures` | One dark plate with no star, aurora or land in the prompt. The passed board shows no stars, they are off by default (RESEARCH.md section 9), and a baked star cannot be switched off |
| Land | `blender-hero-assets`, `film-grade-hardware` | Snow and rock, not metal. Take step 2 (one lit scene, true heights), step 3 (lights that end on the part) and the highlight knee; answer FG2, FG6 and FG7 for snow against rock |
| Code | `rust-best-practices`, `instrument-motion` | Profile, colour, ground line and movers in files without a `Painter`, tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | The wide green area on an OLED; tips and numerals against the lit curtain |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-psychedelic |

## Blender plan

The dash has no metal; the land is its hardware. The recipe is written (on the branch, read at `80dffad0`), and nothing is rendered yet. View: orthographic, 3.6 degrees down, 1,440 x 260 px from (1200, 1836), at 4 master px per 4K px and 256 samples. Seeds 320107 (left), 320123 (right), 320137 (far range) and 32011 (sky). From back to front:

| Part | Material and finish | Light and edge | Runtime file | Check at 1:1 |
|---|---|---|---|---|
| Night sky, `polar_night_airglow_plate` | ComfyUI, 6144 px master: faint green airglow into blue-black, at most 8% luminance | strongest just above the arc, since airglow brightens toward the horizon ([Airglow](https://en.wikipedia.org/wiki/Airglow)); black at the top edge and everywhere under the arc | `night_sky.png` | no star, no aurora, no edge on the black, nothing behind the digits |
| Far range across the fjord | the snow and rock below: 46 peaks, shrunk 6.8 times, their summits 18 px above the ice; at half the contrast (proposal) | a soft crest | in the massif plates | it stands behind the peaks without a line |
| Two peaks: snow | old wind-packed snow: base .70 to .86, roughness .48, fine ripples across the slope | none on cliffs, crests and scoured outcrops | in the massif plates | matte; if it shines like plaster, raise the roughness |
| Two peaks: rock | dark rock: base .02 to .16, roughness .62, grain of 1 to 3 px, streaked down the fall line | cliff bands with benches between them, a broken edge to the snow | in the massif plates | lit snow about ten times as bright as the rock beside it; grain inside the dark patches, which the preview lacks |
| Lake ice | black ice: base .003 to .03, roughness .10 to .42, IOR 1.31, faint wind streaks | a soft reflection under each lit part of the curtain, none behind the digits | in the massif plates | the digits stand on black |
| Light of the curtain | 24 panels of 58 x 60 px along the field arc, coded red, green and blue for its outer, middle and inner third | no key, no fill, no rim | `massif_outer.png`, `massif_middle.png`, `massif_inner.png`, added live in the curtain's colour | every material is pure grey, or the groups mix; both light ratios of AGENTS.md |
| Light of the night sky | a second render with the faint sky alone | fills the shadows | `massif_night.png`, with the coverage | it stays under the curtain's own light |

- **Levels belong to the code.** The recipe scales the three light plates together to full white. r2.1 draws the land at .34 at most. The caps for a baked highlight are 0.35, with p95 at 0.20.
- **Photos for A4:** 02 for the form. For the contrast, [Storfjorden and the Lyngen Alps in moonlight](https://commons.wikimedia.org/wiki/File:Aurora_borealis_above_Storfjorden_and_the_Lyngen_Alps_in_moonlight,_2012_March.jpg) (CC BY-SA 3.0): lit snow .34 to .42, the bare flank beside it .02 to .06 (measured).
- **Stars,** if Lead · Design wants them: `star_field_tile` of the Gt3RsApogee kit (seed 200003, master on Google Drive), as a layer above the arc.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Two tips | `rpm` over idle to `limiter_rpm` | the raw value, no spring; x and y from the field arc, never from the sheet | bead and blade, kit shapes | on r2.1 |
| Violet hem in cruise | `rpm` | nitrogen light is prompt: on and off with the tip, on its frame | lowest tenth of the ray | new |
| Green body | falling `rpm` | rises with the tip; fades as `e^(-t/τ)`, τ 0.30 s at the foot to 0.74 s at the top (a model of the published range, AGENTS.md); ends on 0 under 1e-4 | sprite tint | research |
| Brightness of the sheet | `boost`, or throttle where there is none | `Smoothed`, 0.10 s, on a log scale (proposal); at most 0.50 until the shift zone | sprite tint | research |
| Lean and lift of the sheet | `g_lat`, `g_long` | token `fluidSlosh`, 0.62 s, damping 0.35; 12 degrees at 1.2 g, lift 25% (proposal); every ray leans the same way | top points shift, the arc stays | drawn on r2.1 |
| Fold drift | distance driven | the whole ground line moves along the arc, 220 px in 400 m (proposal); its phase alone leaves the right half flat | ground line | field to confirm |
| Curls | body slip over 3 degrees | a row of vortices spaced 14.1 border thicknesses (computed) | lower border points | drawn on r2.1 |
| Upshift | `gear` | the tips drop on the frame; a pulse runs tip to foot in 0.12 s (proposal) | brightness along the ray | board note |
| Closing and violet border | `shift_rpm` | on its frame, with the curtain at its full level; released 120 rpm lower | border strips, steady | on r2.1 |
| Limiter picture | `limiter_held` (PR 183) | curtain, border and land at 60% and still; the kit holds it 0.5 s and ends it on a gear change | one level for all three | on r2.1 |
| Limiter bead | `on_limiter` | a dark hole (0.004) until the limiter; then 10 Hz, lit on frame 1, the hole again in the dark half; 2 Hz breath with reduced flash | `StrobeClock` | on r2.1, but lit at the shift: change it in the code |
| Light on the land | the lit share of each third of the arc | follows the curtain, no clock of its own | three plates in `BlendMode::Add` | on r2.1 with a stand-in |
| Keogram | time while `race_on` | 240 columns of 0.25 s over 948 px; each is a slice through the live curtain (proposal); glides between columns, stops when parked | ring buffer, no allocation | r2.1 shows noise |

After a gap of 0.09 s or more everything snaps, and no afterglow is replayed. Pulses are left out with reduced flash.

## Reuse

- **Curtain:** r2.1 adds 340 front and 110 back sprites on the folded ground line, each a Gaussian across and the profile up. In the kit that is a `Painter::fill` with an `ImagePaint`, whose `tint` carries the ray's light; `Painter::image` takes no tint. Bench them before anything else is built on them. The chat drew cruise, shift and drift with 388 rays and nothing else, and reports that the look holds (`D:\FH6\dashes\aurora_veil\boards\preflight\P1_sprites_three_states_1050.png`).
- **Colour:** `fh6_kit::optics::{cie_xyz, xyz_to_linear_srgb}` for each line, then `Color::to_oklch` and `from_oklch`, which clip by lowering the chroma at the same hue.
- **Scale top at the car's own limiter:** `amg_mbux_superscreen/mod.rs` does it with `Signals::limiter_rpm`.
- `StrobeClock`, `Hysteresis`, `noise::simplex2`; `common::HeroGear`, `common::speed::TabularSpeed`, `common::shift::LimiterCue`, `common::label::{logo_zone, micro_label}`; `assets/glass/blue_noise_128.png` against banding in the long fades.

## Commands

Run each through its lane; `asset-forge` and `preview-export` come ready-built from GitHub (shared rules, section 10).

```
cargo test -p fh6-clusters aurora_veil
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters aurora_veil build --set aurora_veil
cargo run --release -p preview-export -- --cluster AuroraVeil --out D:\FH6\dashes\aurora_veil\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\AuroraVeil\held_sequence --frames 45-71
cargo run --release -p visual-review -- glance <frame>.png --zone now:X,Y,W,H:2.5
```

## Gaps

- No skill covers terrain or snow, and the hero library has no terrain, snow, ice or light along a curve: the recipe brings its own.
- `Signals::limiter_held` is on `main` since 2026-12-22.
- `img::cap_highlights` is in commit 2e3b1a14, not on `main`; the recipe has no brightness cap of its own.
- `RESEARCH.md` has no section "Housing in the wheel delete".
