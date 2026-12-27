# ApertureNine: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v1r5 | `fh6-hmi-design-rules`, `design:design-critique`, `penpot` MCP on one writer | Draft offline first with `visual-review.exe render-svg`: the lens, the blades, the four rev states, gear "10", the compact frame |
| Glass study for R0 | `rust-best-practices`, `optical-oled-physics-audit` | `OpticalGlass` of r 216 over nine seams and a numeral, under the studio map |
| Studio panorama | `comfyui-hero-textures` | A soft window and softbox for the front element to mirror. Raw scene words only |
| Barrel, rings and blades | `film-grade-hardware`, `blender-hero-assets` | The table below, one scene |
| Code | `rust-best-practices`, `instrument-motion` | The iris maths in a file with no painter, with its tests |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | The one flashing piece on the held limiter, with the ring of light steady; the gear against the blades |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-liquid-glass |

## Blender plan

Nothing is rendered for this layout yet and the recipe is empty. On board v1r4 the barrel is one flat near-black disc, the blades are nine thin lines and the turned ring is two grey wedges. The parts stand below in the order a hand would lift them out, front to back. The glass of r 216 is settled, the other radii are the proposal for v1r5; v1r4 has the turned ring at r 206 to 240 under the glass and the name ring at r 240 to 256.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Name ring, r 230 to 256 | black anodised, fine bead: `mat::anodised` | outer edge rolled over 4 px, a ledge, then a step down | none | to do | a real step beside reference 01, whose band is 14% of the lens's radius (v1r4: 6%) |
| Name engraving, 13 px high | fixed words cut into the ring, white paint in the cut: `mat::ink` | light in the cut's far wall | none | to do | follows the ring's curve; readable at 1:1; the car's name stays live in the logo zone |
| Turned ring, r 214 to 230, lapped over the edge of the glass | spun metal, dark, grooves round the axis: `mat::spun` | one thin line of light that swings with lateral G | none | to do; may be drawn live by the kit | crisp line, not a wedge; no edge of glass in view |
| Front element, r 216 | live `OpticalGlass`: sapphire, uncoated, 1.15 times | the studio only | none | kit | the window's edge runs across wall, blades and seams without a break |
| Barrel wall, r 200 to 214, 20 px deep | matte black, leaning outwards, five turned steps: `Part::lathe` | a lit crest and a dark valley on each | none | to do | the steps crowd towards the glass's rim; seen from above, an upright wall has no width |
| Fixed stop, lip r 197 to 200 | matte black: `mat::matte` | one lit lip; the ring above it throws 26 px of shadow | none | to do | a dark crescent on the blades, on the light's side |
| Nine blades | matte, blackened, one tone; 1.4 px thick, pitched 0.7 degrees, pin end over tip: `Part::mesh` | lit only where an edge faces the key; shadow 6 to 9 px along each seam | none: the grain is finer than a pixel | to do | layers beside references 04 and 14b; nine equal shadows |
| Ring lamp, r 118 to the opening | live radial light | the opening's edge is sharp, the inner edge soft | none | kit | a dark middle with no pad in it |
| Studio map for the glass | the pilot's studio with this dash's panorama | soft window, one strip | ComfyUI panorama | to do | the light's shape can be named in the glass |

Not built: pins, slots and drive ring, which sit at r 310 behind the barrel, and the rear glass, because the middle behind the gear stays black.

How the blades get on screen (proposal): one scene with rings, wall, stop and all nine blades, rendered at 32 steps of closing, 2 px apart. The dash picks the two nearest steps by the opening, not by time, and cross-fades them. The edge of the light is drawn live and exact, so the reading never steps. Then the overlap and every shadow are real. RESEARCH.md 0.6 chose live arcs of kit metal instead; on v1r4 plain arcs read as line art, so they stay as the fallback without assets. If the three light keys differ by less than 0.01 on the blades, ship one key for them.

## Motion plan

No code exists. Constants come from RESEARCH.md, the design tokens, the motion skill or the sums of 2026-12-22; every row is a proposal. In an SLR lens a spring closes the iris and it gains speed as it goes ([US 4,758,859](https://patents.google.com/patent/US4758859A/en)); ours follows the revs and ends on its stop with no rebound.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Blade swing, the one value | rpm from idle to shift point | 11.48 degrees x share, span at least 100 rpm; token spring `ribbon` (0.070 s, 0.9) with feed-forward, none for 0.15 s after a gear change; never past the data, as `approach` in `common/tach.rs` | no picture of its own | proposal |
| Iris opening | the swing | centre distance 2 x 310 x sin(swing / 2), 62 px at the end; stops at r 138 | blade steps, two cross-faded | proposal |
| Turn of the opening | the swing | half of it, 5.74 degrees at most, against the way the seams run out | the same | proposal |
| Seams | the swing | end where cos(angle) = distance / 400; outer end moves 3.2 degrees in all | the same | proposal |
| Dead travel | the swing | the lip hides the first 3 px, 5% of the range | the lip in the plate | proposal |
| Re-open after an upshift | gear change, then rpm | token spring `snap` (0.102 s, no overshoot); one-frame flash on the stop's lip (token `gearChange`), not on the dark seams, left out with reduced flash | the same | proposal |
| Ring of light | area of the opening | one lamp through a smaller hole: 0.70 x area at the shift / area now, so 0.14 at idle, 0.25 at half, 0.53 at nine tenths, 0.70 at the shift | `Gradient::radial` in a `Shape::Polygon` of the exact opening | proposal |
| Shift | `shift_rpm`, `no_shift_cue` | ring and nine arcs steady on their own frame | gradient, arcs | proposal |
| Limiter | `on_limiter` | one piece of at most 42 px with its glow, dark until the limiter, at 10 Hz, lit first, a fifth of the light in the dark half; 2 Hz breath with reduced flash; ring of light and iris held | `Strobe::LIMITER` with a `StrobeClock` | proposal |
| Turned ring's highlight | `g_lat` | `VirtualLight`: -135 degrees, up to 25 more at 1.5 g, 0.150 s | brushed kit metal | proposal |
| Window in the front element | `g_lat` | the same `VirtualLight`, so that ring and glass show one light; its swing never brings the window over the gear | `OpticalGlass` | proposal |
| Ladder | `g_long` | 13 marks of 0.25 g, hysteresis on the lit mark | marks | proposal |
| Boost figure | `boost_psi` in bar | shown above 0.05 bar, hysteresis | text | proposal |
| Depth under G | `g_lat`, `g_long` | token `parallax`: gear 0, blades 2, ring 4 px per g | offsets | proposal |

## Reuse

- `Profile::magnifier(216.0, 1.15, 1.7682)` for the front element, with the gear under it: cap 174 is seen at 200. Traced: r 138 shows content r 120.4 and r 200 shows 177.9, so in the content plane the blades have radius 177.9 and centres 0 to 57.4 px. `contact_image_radius` returns these; the 173.9 of RESEARCH.md is the paraxial value.
- `Brushed::from_principled(0.3, 0.85, Grooves::Concentric(..))` on `OpticalGlass::metal` for the turned ring.
- `common::liquid::atlas_cell(cols, rows, 32, 1.0, index as f32)` for the blade steps, the index held at 31 because the function wraps.
- `HeroGear`, `TabularSpeed`, `VirtualLight`, `signed_bar::SignedSource::LongitudinalG`, `label::shy` for boost, `label::logo_zone`.
- The pilot's studio map, `assets/clusters/liquid_glass/studio_env.png`, until this dash has its own.
- `Part::lathe` with one material per band, `Part::mesh`, `Scene::swing` and `Frame::scaled(2.0)` in the hero library.

## Commands

Run each through its lane (shared rules). `render-svg` needs none.

```
visual-review.exe render-svg v1r5_02.svg --guide --dash aperture_nine
cargo test -p fh6-clusters aperture_nine
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters aperture_nine build --set aperture_nine
cargo run --release -p preview-export -- --cluster ApertureNine --out D:\FH6\dashes\aperture_nine\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\ApertureNine\held_sequence --frames 45-71
```

## Gaps

- The hero library has no iris blade (`geom::blade` is a watch hand) and no lettering part. Both are written in this dash's recipe.
- The kit has no iris shape and no coating colours on `OpticalGlass`. Both are optional.
- No real iris has been timed. Photo 5 of RESEARCH.md is a film of one.
