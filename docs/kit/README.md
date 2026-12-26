# fh6-kit: the cluster author's guide

`crates/fh6-kit` is the GPU 2D/2.5D kit every FH6 WheelDash cluster is built with. A cluster gets crisp vector shapes, bloom, Liquid Glass, motorsport typography and spring motion in a few lines, and costs about 0.2–0.3 ms of GPU at 4K (`docs/perf/render-kit.md`).

Every snippet below is compiled and rendered by `crates/fh6-kit/tests/guide_examples.rs` (section numbers match), so the guide cannot drift from the code. Design decisions are in `docs/adr/0002-render-kit.md`. Complete, working examples: the Liquid Glass pilot `crates/fh6-clusters/src/clusters/liquid_glass/` (rebuilt 2026-11-27 on optical glass: the reference for module shape and for glass; `PorscheAnalog` is the hardware reference) and the two Phase 5 showcase samples in `crates/fh6-clusters/src/kit/`.

Contents: [1 Start](#1-start-a-new-cluster) · [2 Shapes](#2-shapes) · [3 Paint](#3-paint) · [4 Light and material](#4-light-and-material) · [5 Text](#5-text) · [6 Animation](#6-animation) · [7 Effects](#7-effects) · [8 Contract, registry, layout](#8-cluster-contract-registry-layout) · [9 Palette and tokens](#9-palette-tokens-logo-zone) · [10 Check your work](#10-check-your-work) · [11 Rules](#11-rules-that-keep-the-budget) · [12 Shared components](#12-shared-components-fh6-clusterscommon) · [13 Lessons from the pilot](#13-lessons-from-the-pilot)

---

## 1. Start a new cluster

1. Read your family spec in `docs/design/families/`, `docs/design/TOKENS.md` and `docs/design/COMPONENTS.md`.
2. Every catalog cluster already has its module, `crates/fh6-clusters/src/clusters/<snake_name>/mod.rs`, drawing the Phase 7 scaffold. Replace the scaffold with your struct that implements [`Cluster`](#8-cluster-contract-registry-layout) and keep `pub fn make`. Your brief is `spec.md` beside it.
3. It is already registered (`registry::REGISTRY`, generated from `catalog::CATALOG`) and has its golden test. Do not edit those shared files.
4. Render it: `cargo run --release -p preview-export -- --cluster <Theme>` (4 states per view at 4K, crops, the cockpit composite, the 60-frame sequence and badges in `mockups/<Theme>/index.html`), then draw your goldens as [goldens.md](../goldens.md) says: on GitHub, or in WSL.
5. See it live: `FH6_WheelDash --demo --cluster <Theme> --stats` (or set `"CockpitHudStyle": "<Theme>"` in `config.json`), or open the WebGPU page (`cargo run -p web-preview --bin web-preview-build`, then `--bin web-preview-serve`, http://127.0.0.1:5310/?cluster=<Theme>).

**Coordinates.** Draw in **local units = 4K pixels at user scale 1.0, around the anchor** (0, 0). The host sets the transform from the `Layout` (anchor, user scale 0.70–1.40, height offset, target size). Your cluster must fit the view's envelope: cockpit `(-720, -320, 1440, 560)`, hood `(-880, -220, 1760, 400)` (`layout.envelope`). y points **down**; angles are radians, **clockwise from 3 o'clock** (`deg(135.0)` is 7:30, the usual tach start). Use `deg()` for degrees.

**Colours.** Never write a hex value. Every colour comes from `p.palette()` (brand roles and fixed roles) or `p.tokens()`. Colours are linear and premultiplied; `with_alpha`, `fade` and `lerp` keep them correct.

## 2. Shapes

All shapes are analytic signed distances, anti-aliased by exactly one device pixel at any scale, and work with `fill`, `stroke`, `glow` and `shadow`.

```rust
let pal = *p.palette();
// Rounded rect, per-corner radii.
let pod = Rect::from_xywh(-200.0, -60.0, 400.0, 120.0);
p.fill(&Shape::round_rect(pod, Radii::new(24.0, 24.0, 8.0, 8.0)), pal.roles.ink_ghost);
// A 1 px specular rim, exactly one device pixel at any scale.
p.stroke(&Shape::round_rect(pod, 24.0), pal.roles.rim_specular, Stroke::rim_px(1.0));
// Arc: tach track 135° -> 405°, round caps.
p.fill(&Shape::arc(Vec2::ZERO, 260.0, 18.0, deg(135.0), deg(270.0), Cap::Round), pal.roles.ink_ghost);
// Tick ring: 37 ticks, every 4th major.
p.fill(
    &Shape::Ticks(TickRing::new(Vec2::ZERO, 300.0, deg(135.0), deg(270.0), 37).major(4, 34.0, 5.0)),
    pal.roles.ink,
);
// Tapered needle (tokens: 14 px base, 3 px tip) and its hub.
p.fill(&Shape::needle(Vec2::ZERO, deg(200.0), 240.0, 40.0, 14.0, 3.0), pal.primary_text);
p.fill(&Shape::circle(Vec2::ZERO, 24.0), pal.roles.ink_muted);
// Polyline and polygon (points live in your struct or a stack array: no allocation).
let pts = [vec2(-300.0, 200.0), vec2(-200.0, 150.0), vec2(-100.0, 190.0)];
p.fill(&Shape::Polyline { points: &pts, width: 6.0, closed: false }, pal.accent);
p.fill(&Shape::Polygon { points: &pts }, pal.secondary.with_alpha(0.3));
// Chevron and a segmented LED bar lit to 6.5 of 12.
p.fill(&Shape::Chevron { center: vec2(320.0, 0.0), size: vec2(40.0, 60.0), thickness: 8.0, angle: 0.0 }, pal.accent);
p.fill(
    &Shape::Bar(SegmentedBar {
        rect: Rect::from_xywh(-300.0, 240.0, 600.0, 24.0),
        count: 12, gap: 6.0, lit: 6.5, radius: 4.0,
        unlit: pal.roles.ink_ghost,
        axis: fh6_kit::Axis::Horizontal,
    }),
    pal.roles.go,
);
// Glow and drop shadow from the same shape.
let orb = Shape::circle(vec2(0.0, -200.0), 20.0);
p.shadow(&orb, Shadow::new(vec2(4.0, 6.0), 8.0, pal.roles.oled_black.with_alpha(0.6)));
p.glow(&orb, pal.accent, Glow::new(16.0, 0.6));
p.fill(&orb, pal.roles.ink);
```

| Shape | Notes |
|---|---|
| `Shape::rect`, `round_rect(rect, radii)` | `Radii::new(tl, tr, br, bl)` or one radius |
| `circle`, `ring`, `arc(center, r, thickness, start, sweep, Cap)` | negative sweeps run anticlockwise |
| `line(a, b, width)`, `needle(pivot, angle, len, tail, base_w, tip_w)`, `Shape::Line { .. }` | tapered capsules; `Cap::Butt` makes a trapezoid |
| `Shape::Polyline`, `Shape::Polygon` | even-odd fill; cost grows with point count |
| `Shape::Ticks(TickRing)` | one instance for the whole ring |
| `Shape::Chevron`, `Shape::Bar(SegmentedBar)` | a bar's lit cells take the paint **at each cell centre**, so a hard-stop gradient gives per-LED stage colours |
| `Shape::SevenSeg { rect, thickness, mask }` | `shape::seven_seg_mask('8')`; VFD digits |

Strokes: `Stroke::new(w)` (centred), `inner(w)`, `outer(w)` in local units, `Stroke::rim_px(px)` in device pixels. `p.glow(shape, paint, Glow { sigma, intensity, fill_inside })` is a Gaussian of the distance (no extra pass). `p.shadow` uses an erf edge; draw it before the shape. Use the tokens' glow lobes: `p.tokens().glow.hot.lobes()`.

State: `p.save()` / `p.restore()` or `p.scoped(|p| ..)` around `translate`, `scale`, `rotate_about`, `transform`, `set_opacity`, `set_blend`, `clip(rect, radius)`. `p.device_px()` is one device pixel in local units; `p.set_transform(Affine::IDENTITY)` draws in target pixels.

## 3. Paint

```rust
let pal = *p.palette();
let r = Rect::from_xywh(-300.0, -40.0, 600.0, 80.0);
p.fill(
    &Shape::round_rect(r, 40.0),
    Gradient::linear(r.at(0.0, 0.5), r.at(1.0, 0.5))
        .stop(0.0, pal.roles.go)
        .stop(0.85, pal.roles.caution)
        .stop(1.0, pal.roles.warning),
);
p.fill(
    &Shape::circle(Vec2::ZERO, 120.0),
    Gradient::radial(Vec2::ZERO, 120.0).stop(0.0, pal.roles.ink).stop(1.0, pal.primary.with_alpha(0.0)),
);
p.fill(
    &Shape::ring(Vec2::ZERO, 200.0, 12.0),
    Gradient::conic(Vec2::ZERO, deg(-90.0)).stop(0.0, pal.primary).stop(1.0, pal.accent),
);
let logo = Rect::from_xywh(-60.0, 100.0, 120.0, 60.0);
p.fill(&Shape::round_rect(logo, 8.0), ImagePaint::new(image, logo).tint(pal.roles.ink));
p.scoped(|p| {
    p.set_blend(BlendMode::Add);
    p.fill(&Shape::circle(vec2(150.0, 0.0), 60.0), pal.accent.with_alpha(0.3));
});
// A strip of an image along a path: one node for each cross-section.
p.ribbon(
    image,
    (0..=12).map(|i| {
        let t = i as f32 / 12.0;
        let (sin, cos) = deg(200.0 + 140.0 * t).sin_cos();
        RibbonNode {
            ends: [230.0, 260.0].map(|r| vec2(r * cos, r * sin)),
            depth: [1.0; 2],
            uv: [vec2(t, 0.0), vec2(t, 1.0)],
            tint: pal.accent.with_alpha(t),
        }
    }),
);
```

- Gradients: up to 8 stops, `Spread::{Pad, Repeat, Reflect}`, interpolated in linear premultiplied light. Two stops at the same offset make a hard edge. Coordinates are in the shape's local space, so gradients move with transforms.
- Images: load once in your cluster's constructor with `setup.images.load_file(device, queue, path, svg_size)` (`.png`, `.ktx2` (RGBA8 or BC7, optionally zstd), `.svg` through resvg). In the overlay a `.png` comes in beside the frames: you get its id and size at once, threads read and decode it, and your dash is shown when every picture that its constructor asked for is in (section 8). A picture you ask for later pops in. A file that turns out to be damaged while a thread decodes it has your dash built again, and then `load_file` returns the error: draw something without the picture. Images get mips; `ImageWrap::Repeat` tiles. `p.nine_slice(rect, image, insets, uv_insets, tint)` keeps corners. `ImagePaint::relight(Relight { swing, center, half, ambient, pool, veil })` lights an image that holds one grey surface rendered under three key positions in its colour channels (red -160°, green -135° at rest, blue -110°): the kit mixes two neighbours by `swing` and adds a soft pool, so a still texture's glints travel with the key for one fill (the scrim's carbon plate).
- Ribbons: `p.ribbon(image, nodes)` lays a strip of an image along a path: a road, a light trail, a wall in perspective. Each `RibbonNode` is one cross-section: its two `ends`, how far each is from the eye (`depth`; the same number everywhere for a flat strip), what each end reads (`uv`, 0..1: it does not tile, so a long strip starts again at the end of its cell) and its own `tint` (alpha 0 adds light). Neighbours share their two corners, so pieces meet without a seam and no light is added twice. Use it instead of a polygon for each piece: 4,096 nodes a frame, no paint each, and ribbons that follow each other with the same blend mode and image are one draw call.
- Blend modes: `Normal` (default), `Add`, `Screen`, `Multiply`. A change of blend mode or image starts a new draw call: group draws by blend and image.

## 4. Light and material

```rust
let pal = *p.palette();
// Light that lives under the glass: the pieces bend it.
p.fill(&Shape::arc(Vec2::ZERO, 150.0, 16.0, deg(135.0), deg(200.0), Cap::Round), pal.primary);
// Optical glass: a dome and a pill that merge like liquid. It bends the scene as it was
// when its layer began, so draw the layers it should bend before the layer.
let mut glass = p.tokens().optical_glass(&pal);
glass.aim(deg(-135.0), deg(40.0), Vec2::ZERO);
let pieces = [
    Piece::circle(Vec2::ZERO, 190.0).dome(110.0, 12.0),
    Piece::pill(Rect::from_xywh(150.0, -40.0, 320.0, 80.0)).section(18.0, 26.0, 8.0),
];
p.layer(LayerOptions::glass(0.0), |p| {
    p.fill(&Shape::Blob { pieces: &pieces, smooth: 18.0 }, glass);
});
// The legacy slab glass, still used by the OSD until it is rebuilt on optical glass.
let slab = p.tokens().glass(pal.glass_tint);
p.layer(LayerOptions::glass(18.0), |p| {
    p.fill(&Shape::round_rect(Rect::from_xywh(-400.0, 220.0, 800.0, 120.0), 48.0), Glass { ..slab });
});
// Bloom is earned: only glance ranks 1–3 go in a bloom layer.
p.layer(LayerOptions::bloom(), |p| {
    p.fill(&Shape::arc(Vec2::ZERO, 120.0, 16.0, deg(135.0), deg(200.0), Cap::Round), pal.primary);
});
// A blurred UI layer.
p.layer(LayerOptions::blurred(12.0), |p| {
    p.fill(&Shape::rect(Rect::from_xywh(250.0, 50.0, 80.0, 80.0)), pal.secondary);
});
```

- **Bloom** (`LayerOptions::bloom()` or `Bloom { threshold, intensity }`): everything in the layer writes light into the emissive buffer, bloomed once per frame by a 5-level dual-filter (Kawase) pyramid. Tokens: only shift lights, gear, speed and the tach fill or needle bloom; labels, bezels, tyres and the G-ball never do. Bloom adds about 0.05–0.1 ms of GPU.
- **Optical glass** (`OpticalGlass`, start from `tokens.optical_glass(&palette)`): physically based, with every equation in [`docs/specs/optics.md`](../specs/optics.md) and a CPU reference in `fh6_kit::optics`.
  - **Shape.** The glass surface is a height profile over the shape's outline: `thickness` (rise above the rim), `bevel` (width of the rounded edge) and `base` (glass under the rim). `Piece::dome(height, base)` curves the whole top (a lens, a half rod); `Piece::section(thickness, bevel, base)` gives a flat top with a rounded edge. Any other shape takes `OpticalGlass::profile`.
  - **Liquid groups.** `Shape::Blob { pieces, smooth }` is the smooth union of its pieces: closer than a few `smooth` they bridge and fuse, with no crease in the normals. Animate positions, sizes and `smooth` to merge and split. A blob also fills, strokes, glows and shadows like any shape.
  - **Smooth stars.** `Outline::Polar { center, radius, mode_a: (n₁, a₁), mode_b: (n₂, a₂), phase }` is the curve r(θ) = radius · (1 + a₁ cos n₁(θ − phase) + a₂ cos n₂(θ − phase)): a drop's lobes as one piece, with no crease along a lobe (a star built from capsules creases along every spine, because a distance field has a ridge on each piece's axis). Two modes let one grow as the other recedes. Its distance is to the nearest point of the curve found within one lobe pitch either side of the point's angle (exact distances to 24 chords, then two Newton steps): for n ≤ 24 and a₁ + a₂ ≤ 0.45 it overestimates by at most `POLAR_DISTANCE_SLACK` (1.2%) of the radius within `POLAR_BAND` (17%) of the curve, where anti-aliasing and smooth unions read it, and by at most `POLAR_DEEP_SLACK` (8%) within `POLAR_DEEP_BAND` (40%), where only a wide bevel's height does (unit test against a brute-force distance). A first-order estimate, (ρ − r) ÷ √(1 + (r′ ÷ ρ)²), was tried and overestimated by up to 44 px within 8 px of a narrow crest, so it is not used. Added by `KineticLiquidMetal`.
  - **What it does per pixel:** the normal from the profile, exact Fresnel reflection of the environment (`Environment::Studio`, `Uniform` or `Map(image)`) and of the key light (a GGX lobe), Snell refraction of what is under the piece with one index per channel (real dispersion), and Beer-Lambert absorption over the path (`tinted`). Rims also mirror the plane the piece sits on, so a piece picks up its neighbours' light.
  - **Light.** `glass.aim(azimuth, elevation, tilt)` points the key light and turns the environment with it; drive the azimuth from `common::VirtualLight` and the tilt from G.
  - **Order.** It bends the scene **as it was when its layer began**. Draw the light and the numerals that live under the glass, then `p.layer(LayerOptions::glass(0.0), ..)` with the glass, then on top only what no piece covers (the pilot's foot row). A frost sigma of 0 skips the blurred copy (three passes cheaper); give a sigma only if `frost` is above 0. Glass cannot bend other glass in the same layer.
  - **Materialise.** Ramp `materialize` from 0 to 1: thickness grows, so lensing and highlights grow in. Never fade opacity.
  - **Ripple.** `glass.ripple = Ripple { center, radius, amplitude, wavelength }` adds a ring wave to the surface, as a liquid has. Animate `radius` outwards and `amplitude` to 0. Over a numeral keep the steepest slope (2π × amplitude / wavelength) under 5°: through 100 px of glass that already moves its edges by 3 px.
  - **Magnifier.** `glass.with_profile(Profile::magnifier(radius, m, n)?)` on `Shape::circle(centre, radius)` is a contact loupe that magnifies what is under its centre `m` times by the law of optics §4 (an oblate dome up to ×n, a hemisphere on a base above it). Only a circle magnifies both ways; a capsule magnifies across its long axis only. Sapphire is flattest at ×2.5 and folds into a mirrored band under the rim from ×2.75 on (`optics::contact_fold_radius`). Grow the base (or `materialize`) to zoom in. A sliding lens runs its image backwards at `(1 − m) v` (`optics::moving_lens_image_velocity`, `moving_lens_smear`).
  - **Standing waves.** `glass.standing = StandingWaves::symmetric(center, k, count, amplitude, turn).still(radius, width)` adds a sum of up to 6 standing plane waves sharing one wavenumber `k` (radians per local px, `2π / wavelength`): 2 waves make squares, 3 hexagons, 6 a twelve-fold quasi-pattern. Set `k` from the revs and the amplitudes and phases (`waves_mut()`) every frame; nothing is baked. `still(radius, width)` pins the surface flat around the centre (a post) and eases it in over `width`. The normals are exact (one sin/cos pair per wave per pixel), the waves widen the pixel footprint so fine waves do not sparkle, and `amplitude` scales with `materialize`. `StandingWaves::sample(p)` is the CPU mirror (height, gradient). It costs a second paint record, only while a wave moves. Optics §2.
  - **Liquid metal.** `OpticalGlass::metal(Conductor::mercury())` (or `Conductor::chromium()`, `Conductor::grey(n, k)`, `Conductor::from_permittivity(e1, e2)`) makes the piece a conductor: the exact Fresnel of its complex index per channel, from measured tables, no refraction, no transmission, opaque. It keeps the profile, the ripple, the standing waves, the environment and the key light, and still draws in a `LayerOptions::glass` layer. Over black it shows only what it mirrors, so off pixels stay off. Optics §3, conductors.
  - **Ring light.** `glass.ring = RingLight::new(angle_off_axis, width, radiance).arc(from, to)` adds a ring of lamps round the view axis to the studio or map (radians; azimuths clockwise from 3 o'clock, `to` clockwise from `from`, a whole turn is the full ring). A mirror facet tilted `ring.facet_tilt()` (half the angle) towards a lit azimuth mirrors it, so a liquid metal's gentle waves glow along that slope, as in a Faraday-wave photograph, where the studio alone mirrors black within 44° of the axis. Fixed to the screen; drive the arc and radiance per frame (an rpm ring). `RingLight::radiance_toward(dir, spread)` is the CPU mirror. Shares the standing waves' second record. Optics §7, ring light.
  - **Multilayer stacks.** `optics::multilayer(n0, &layers, ns, nm, cos)` gives R and T (s, p and unpolarised) of any stack of lossless `Layer { index, thickness_nm }` by the characteristic matrix; `quarter_wave_stack(high, low, pairs, design_nm, order)` and `Layer::quarter_waves` build mirrors and coatings; `multilayer_colours` gives the reflected and transmitted linear sRGB under white light; `stack_effective_index` and `angle_shifted_wavelength` give the blue shift. CPU only, in `f64`: bake a table at load (a 256 × 81 table of 16 layers is about 40 ms). Optics §9, multilayer stacks.
  - **Brushed metal.** `glass.brushed = Some(Brushed::from_principled(0.3, 0.85, Grooves::AlongOutline))` (or `Brushed { across, along, grooves }`) makes the key light's lobe anisotropic GGX. `Grooves::AlongOutline` brushes a stroke along its length and turns a disc; `Fixed(angle)`, `Concentric(centre)` (lathe-turned) and `Radial(centre)` (sunray) set them directly. The highlight stretches across the grooves. CPU mirror: `optics::ggx_specular_aniso`, `groove_frame`. Shares the second record with the waves and the ring. Optics §7, brushed metal.
  - **Light guides and fibres** (CPU maths for dashes that draw them). `Dispersion::PMMA`. Edge-lit slabs: `critical_angle`, `edge_light_is_trapped`, `uniform_etch`, `graded_etch` (+ `graded_etch_top_escape`), `etch_step` (march any etch profile, energy-exact), `opposite_edge_exit`, `led_mixing_distance`. Fibres: `numerical_aperture`, `acceptance_half_angle`, `guided_internal_angle`, `bend_leak_free_ratio`, `bend_loss`, `modal_spread`, `side_glow_attenuation`. Optics §4, light guides and fibres.
  - **Fusing.** Two outlines a gap apart touch when a blob's `smooth` reaches 0.72 of the gap. Raise `smooth` to make pieces reach for each other and fuse through a neck without moving them.
  - **What you will see on black.** Clear glass over black shows only where an edge mirrors a light. The studio (`Environment::Studio`, or a map built with the same lights) has a horizon ring, a key strip and a far strip, so a rounded edge shows one thin line along its whole outline and a shorter one inside it. A flat-topped piece with a narrow edge (`bevel` about 20 to 26 px on a 300 px piece) gives thin rims; a wide bevel makes a pillow with thick highlights. A dome (`Piece::dome`) is a real lens: it magnifies what is under its middle and bends what is under its rim. A face tilted θ mirrors the direction 2θ off the view axis, and the studio is dark within 44° of that axis (a map built for it is black there; the analytic studio has only a faint sky), so keep numerals where the surface tilts less than 22° and no reflection crosses them (`fh6_kit::optics::Profile::normal` tells you where; `docs/specs/optics.md` §7).
  - `refraction: Refraction::World` also bends the captured game frame when the user enables it (`"GlassRefraction": true`).
- **Legacy slab glass** (`Glass`, `tokens.glass(palette.glass_tint)`): a tinted panel with a painted rim and sheen. It is not physically based and is kept only for the OSD and the few components still on it; do not use it in new work.
- **Blur** (`LayerOptions::blurred(sigma)`): the layer is Gaussian-blurred (on a downsampled pyramid level) and composited.
- Layers nest. Opacity on a layer multiplies its draws.

## 5. Text

```rust
let pal = *p.palette();
let ts = p.tokens().type_scale;
let display = p.fonts().role(fh6_kit::FontRole::Display);
let label_font = p.fonts().role(fh6_kit::FontRole::Text);
// Hero gear: cap height from the tokens, centred on the cap middle.
p.text(vec2(0.0, -60.0), "4", &TextStyle::new(display, ts.gear_compact).paint(pal.roles.ink));
// Tabular speed, 3 fixed cells, ghost 8s.
let speed_style = TextStyle::new(display, ts.speed_compact).paint(pal.roles.ink).tabular();
p.number(vec2(0.0, 90.0), speed, 3, &speed_style, Some(pal.roles.ink_ghost.into()));
// Micro-label: tracked caps in the label ink.
let label = TextStyle::new(label_font, ts.micro_label)
    .paint(pal.roles.ink_label)
    .tracking(ts.label_tracking)
    .align(Align::Center, VAlign::CapTop);
p.text(vec2(0.0, 150.0), "MPH", &label);
```

- Sizes are **cap heights** (tokens `type.scale`: gearHero 200, speedHero 112, metricPrimary 44, microLabel 16, nano 12 minimum). A user font keeps the same optical size.
- Faces are bound to roles from tokens `type.fonts` (`Display` = Saira Condensed, `Text` = Titillium Web, `Dial`, `Wide`, `Tech`, `Fluid`, `Aviation`, `Light`, `Race`). The host loads `assets/fonts/` (Phase 6 pack) and the user `fonts/` folder and calls `Kit::bind_font_roles`; until the pack is installed every role is the embedded Noto Sans. A specific weight: `p.fonts().find("Saira Condensed", 700, false)`.
- **Category type sets** ([docs/design/fonts.md](../design/fonts.md)): each catalog category has five OFL faces that fit it, in `fh6_clusters::common::type_sets`. `TypeSet::of(category).resolve(setup.fonts)` gives the hero, figures, label and wordmark faces (preloaded, token roles where a family is missing); `face("Doto")` picks another face of the set. `Fonts::tabular_fit_tracking(font, air)` is the tracking that makes the 0.60 em tabular cell fit a wide face's digits. Glyphs whose contours overlap (many variable fonts) are repaired after MTSDF generation, so they draw without hairline cracks. A variable family loads the `wght` instances its `fonts.json` entry lists (`instances`), else 300 / 400 / 500 / 600.
- `Figures::Tabular` (`.tabular()`) puts every digit in a fixed 0.60 em cell; with `.tracking(p.fonts().tabular_tight(font))` the cell is as wide as the face's widest digit. `p.number` adds ghost 8s when asked and never allocates.
- `Figures::Set` (`.set_figures()`) is for one whole number, such as a speed: `p.number` stands its digits by their ink with the same air between them. Right-aligned the last digit never moves; centred it steps only at 10, 20, 100 and 200 (`Fonts::set_room`, which also places a unit beside it). `Fonts::set_width` and `set_field` measure it. Leave out the tabular tracking.
- `.stretched(w)` draws letters `w` times as wide at the same height. Kerning is measured once per face; `tracking` is in em; `weight` (-1..1) and `slant` are synthetic fallbacks when a face is missing.
- `p.text` returns the set bounds; `p.measure` measures without drawing. Characters not yet in the atlas appear on the next frame (generated after the frame). In the overlay threads make them, 6 to 20 ms each, and a letter brings the rest of its figures or alphabet, so your dash is shown when it has what its first frames draw. A word in another script that shows only later belongs in `Fonts::preload_text` in the constructor. The atlas holds about 25 whole faces: once it is full, a new one takes over the letters of the faces drawn last, and the others are made again when they are drawn.

## 6. Animation

```rust
struct Needle {
    spring: Spring,
    g: Smoothed<f32>,
    shown_speed: Hysteresis,
}

impl Needle {
    fn new(tokens: &Tokens) -> Self {
        Self {
            spring: Spring::new(tokens.springs.needle, 0.0),
            g: Smoothed::new(0.0, 0.06),
            shown_speed: Hysteresis::new(0.0, 0.6),
        }
    }
    fn update(&mut self, rpm: f32, rpm_rate: f32, g_lat: f32, speed: f32, dt: f32) -> i64 {
        self.spring.update_tracking(rpm, rpm_rate, dt);
        self.g.update(g_lat, dt);
        self.shown_speed.update(speed)
    }
}
```

- `Spring` is closed-form (period `T`, damping `zeta`): exact at 60/120/144 Hz, any `dt`. Use the tokens' springs (`needle`, `ribbon`, `snap`, `fast`, `light`, `gBall`, `fluidSlosh`, ...). `update_tracking(target, target_rate, dt)` adds feed-forward so a climbing needle lags less than one 60 Hz frame.
- `Smoothed<T>` (f32, Vec2, Color) for noisy channels; `Hysteresis` for the speed digit (changes only when the value moves by 0.6); `Easing` (tokens' M3 curves, 256-entry LUT); `Tween`; `Strobe::LIMITER` (10 Hz, 50%) and `Strobe::breath` for reduced-flash mode.
- Animate only from `FrameInput::dt` and `t`, never a wall clock. Return `true` from `Cluster::animating` while something still moves without new telemetry, so the host renders between packets.
- A dash is built again on every camera change, so what it remembers is lost. One that draws its own past (a trace, a trail, a lap) returns `true` from `Cluster::keeps_over_view_change`: when the new view shows the same dash, the host keeps the build and only the view changes. It must then read `FrameInput::view` and `Layout::view` every frame and load what every view needs in `make`.
- The same dash names its past in `Cluster::history`: the seconds it shows, and a function for packet fields it reads and a review leaves at zero (the wheels). `fh6_clusters::review::Driver` then drives it up to each review state (pedals, gears, a road with a world position), so a still shows a past and not a flat line. Only reviews ask; the overlay never does.
- Ready-made components with token motion: `fh6_clusters::common::{ShiftLights, GearGlyph, SpeedReadout, VirtualLight}`.

## 7. Effects

```rust
let pal = *p.palette();
emitter.update(dt, vec2(0.0, 100.0));
emitter.draw(p, Some(6.0));
let plate = Rect::from_xywh(-300.0, -200.0, 600.0, 200.0);
p.fill(&Shape::round_rect(plate, 32.0), ImagePaint::new(dye, plate));
// 2.5D road under the speed: the ADAS camera and the curvature model.
let cam = Camera25::adas(900.0, 900.0, 0.0, 120.0);
let road = RoadCurve::from_motion(0.3, 30.0, 0.05);
let mut edge = [Vec2::ZERO; 18];
for offset in [-1.8, 1.8] {
    let n = road.project_line(&cam, offset, 1.8, 44.0, &mut edge);
    p.fill(&Shape::Polyline { points: &edge[..n], width: 3.0, closed: false }, pal.roles.hairline);
}
```

- **Particles** (`particles::Emitter::new(capacity).with_config(EmitterConfig { .. })`): fixed pool, seeded, optional curl-noise advection; `draw` fills circles with an optional glow.
- **Fluid** (`fluid::Fluid::new(device, w, h, FluidConfig::default())`): GPU stable fluids (advection, vorticity, 20 Jacobi iterations). Register its dye once (`setup.images.register_view(device, fluid.dye_view(), fluid.size())`) and paint it like any image; `splat(uv, force, color, radius)` and `step(queue, encoder, dt)` or `step_submit(device, queue, dt)` each frame. 256x128 costs about 0.3 ms of GPU.
- **Noise**: `noise::{simplex2, simplex3, fbm2, curl2}` on the CPU and the same functions in WGSL (`noise::WGSL_NOISE`).
- **2.5D**: `perspective::Camera25` (eye at (0, 1.85, -3.4) m) projects world points; `RoadCurve::from_motion(yaw_rate, speed, slip)` bends the road with `kappa = omega / V` (guarded below 2 m/s).
- **Meshes** (ADAS cars): upload once (`setup.meshes.upload(device, queue, &MeshData::from_glb(bytes)?)`, or `MeshData::car_proxy(l, w, h)` until Phase 6's glTF cars), then each frame:

```rust
let cam = Camera25::adas(900.0, 900.0, 0.0, 0.0);
let viewport = Rect::from_xywh(-400.0, -200.0, 800.0, 400.0);
p.mesh(&MeshDraw {
    mesh: car,
    model: fh6_kit::math::Mat4::translation(fh6_kit::math::vec3(0.0, 0.0, 3.2)),
    view_proj: cam.view_proj(&viewport),
    eye: cam.eye,
    viewport,
    color: p.palette().primary,
    rim: Color::WHITE.with_alpha(0.6),
    light: fh6_kit::math::vec3(0.3, 1.0, -0.4),
    shading: MeshShading::Matcap,
});
```

`cam.view_proj(&viewport)` reproduces `cam.project` exactly, so cars sit on the 2D road you draw with the same camera.

## 8. Cluster contract, registry, layout

```rust
struct MyCluster {
    rpm: Spring,
    frac: f32,
}

impl Cluster for MyCluster {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        self.frac = self.rpm.update_tracking(s.rpm_fraction, s.rpm_rate / s.max_rpm.max(1.0), input.dt);
    }
    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = *p.palette();
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::arc(Vec2::ZERO, 260.0, 20.0, deg(135.0), deg(270.0 * self.frac), Cap::Round), pal.primary);
        });
    }
    fn animating(&self) -> bool {
        !self.rpm.settled(self.frac, 1e-4)
    }
}
```

- `update(&mut self, &FrameInput)`: `telemetry` (raw packet), `signals` (decoded and smoothed: speed in the user's unit (`signals.unit`), the user's power unit (`signals.power_unit`: show power in it, never by the speed unit), rpm and its rate, `rpm_fraction`, `shift_fraction`, `Gear`, pedals, smoothed G and slip, yaw rate, position), `dt`, `t`, `config`, `palette`, `tokens`, `fonts` (display / text / wide, with the user's font override), `logo`, `view`, `limiter_style` (the driver's `LimiterStyle`: Strobe, Breath or Steady) and `reduced_flash` (the old flag, `limiter_style.reduced_flash()`, which goes once every dash reads `limiter_style`). **A new dash reads `limiter_style` before its closing gate**, with a test like the shipped dashes' (`no_gpu::assert_follows_the_limiter_style`).
- `draw(&self, &mut Painter, &Layout)`: record only; no state changes, no allocation.
- Each cluster module exports its constructor, and the registry row (generated once in Phase 7 from `catalog::CATALOG`, never edited by a cluster chat) points at it:

```rust
fn make_my_cluster(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(MyCluster::new(setup)) // load images, meshes and fonts here, once
}
// the row in registry::REGISTRY (already there for every catalog cluster):
ClusterEntry { theme: ClusterTheme::BoschDdu, name: "Bosch DDU", family: "raceDash", make: make_my_cluster },
```

**How the overlay changes dashes.** With the menu open, or for another car, the dash before goes on until yours is complete. On a camera change it goes at once, because the dash blocker has to stand on the car's own dials in that frame; if everything of yours is there, yours is live in the same frame. Until it is complete yours gets `update` with every frame's values and is drawn without being shown (`Kit::rehearse`). Its time stands still meanwhile (`FrameInput::held`: `dt` and `t` are 0), so what it does on its first frames, such as glass that grows in, begins when it shows. Bring a font that is not in the pack with `Fonts::load` and name its text with `Fonts::preload_text` in your constructor: its letters and their spacing are made on the threads too, and your dash waits for them.

A host that wants this calls `Kit::load_in_background` once and `Kit::arrive` before every `begin_frame`. It builds a dash inside `Kit::awaiting`, which returns what that dash waits for (`Awaited`: its own pictures and letters, nobody else's), and gives that to `Kit::rehearse` in every frame until it says yes. When `Awaited::has_failed` is true a picture's file is damaged: build the dash again. `Kit::follow` looks the same up for pictures that no dash draws. A dash that is not drawn in every frame can lose its letters when the atlas makes room: rehearse it again when `Fonts::times_dropped` has changed. Goldens, `dash_gates` and `preview-export` load on the spot, as before.

`ClusterTheme` stays the identifier (config values). Every theme has its own row; until its cluster chat builds it, its module draws the Phase 7 scaffold (`common::scaffold`).
- `Layout`: `anchor` (target px), `scale` (target px per local unit), `height_offset`, `view` (`Cockpit`, `Hood`, `Chase`), `envelope` (local), `safe` (target px). Draw in local units; use `layout.view` to adapt (hood: wider, lower, frameless).

## 9. Palette, tokens, logo zone

- `Palette` (in `p.palette()` and `FrameInput::palette`): `primary`, `secondary`, `accent`, `shift`, their text-safe versions `primary_text` / `accent_text` (lifted to at least 7:1 on black, for digits and thin lines), `glass_tint`, the fixed `roles` (`warning`, `caution`, `go`, `ink`, `ink_muted`, `ink_label`, `ink_ghost`, `hairline`, `rim_specular`, `oled_black`) and `rev_stage(fraction)`.
- The host picks the palette from config: factory (the car's brand from `car_brands.json` by ordinal, then `DEFAULT`, then your family), custom (`ColorMode: "Custom"` + hex values), random (`"Random"`, seeded by `PaletteSeed`; harmonious, never within 25° of the warning hue, OLED-safe), or `Palette::family(tokens, "<family>")`.
- The shift colour never comes from the car's brand: 18 of the 37 brands flash white (the limiter's own light) or red (an alarm). A new dash draws with `input.palette.with_family_shift(input.tokens, "<family>")`; one that copies real hardware keeps the colour in its photo.
- `Tokens` (`p.tokens()`): springs, easings, durations, glow lobes, bloom chain, glass, type scale, rev stages, layout anchors and envelopes, family palettes, font roles. Bound from `data/design_tokens.json` (v3.2); missing keys fall back to the v3 values.
- Logo zone: `fh6_kit::logo::draw(p, zone, &logo, &LogoStyle::new(fonts.wide))` (set the style's `tint` and `text` to one ink role, so the image and its name look alike, as `common::label::logo_zone` does) fits the brand image with brand-safe padding and optical centring, else sets the brand name, else the custom name, in the wide face (14 characters at most, cut at a word). It follows `Logo::zone` (the config's `LogoZone`, the OSD's "Logo shows" row) with no code in the dash: `Brand` as above; `Name` sets the custom name as the wordmark and never draws the image; `Both` fits the image (else the brand's wordmark) in the top part of the zone and sets the custom name on a line under it (`logo::split_both`, `logo::fit_both`: inside the brand-safe padding, the line 34% of the inner height, an 8% gap, the same 2% optical lift). An empty custom name shows the brand in every mode, and a `Both` logo without a brand shows the name alone. `Tjx` is TJX's own logo in place of the brand: the dash gets it as a `Brand` with an empty custom name. It keeps its own colour (`MipChain::in_own_colour`, set by `"own_colour": true` in `logos.json`): whatever ink a dash paints it with, the painter takes only the light the ink shows, its opacity included, times `images::OWN_COLOUR_LIGHT` (3) and at most `OWN_COLOUR_MOST` (0.75), so a dark shadow stays dark and no tint colours it (what the picture may not have in light it gets in opacity: the labels' white at 0.47 becomes 0.75 at 0.88); `LogoStyle::own_light` holds it lower in a dash whose Face light is down or whose logo is wide. A print dimmer than the label ink goes through `common::label::logo_zone_at` with a `LogoPrint` (the light that shows, what lies behind, the most light for a picture in its own colour), not through `set_opacity`: the label ink is dim by its opacity already, and a second one dims the logo twice. A dash that puts an image of its own in the zone (a maker's wordmark) draws it with `logo::draw_image(p, zone, image, &logo, &style)` so the mode still applies. A dash that draws its logo zone with its own code still shows the custom name in `Name`, because the host empties the brand's image and name for it (`Logo::with_zone`), so its usual fallback reaches the custom name; for `Both` it reads `logo.zone` and `logo::name_line` itself. All of it is allocation-free (`wordmark` and `name_line` write into a 64-byte buffer).
- Where `FrameInput::logo` comes from: the host fills it, so a cluster only draws it. `LogoIndex::zone_brand` names the car's brand (from `assets/logos/logos.json`) and the name the wordmark falls back to, or TJX's own logo when the zone is set to it. The host keeps one `CarLogo` and makes three calls: `show(brand, custom_name, zone)` when the car or a setting changes (for `LogoZone::Name` with a custom name it loads no dial and the name shows at once), `poll` on each drawn frame while `busy`, and `new_kit` after a device loss; `logo()` is what goes into `FrameInput::logo`. Its `DialLoader` decodes the brand's dial on a worker thread once per brand per kit (again after a device loss), then uploads the levels from 512 px down (`DIAL_TEXTURE_SIDE`: the widest zone draws a dial at most 320 px across) in steps over the frames that follow: each `poll` creates the texture or copies slices of at most 128 KiB until 0.05 ms has gone (`STEP_BUDGET_MS`), and always takes one step. On the PC a step costs about 0.1 ms, so a frame takes one and a dial is in after 11 to 19 frames. Until the dial is in, `logo()` has the names marked `loading` and the zone draws nothing (a dash with its own logo-zone code must do the same); a read that hangs for `NAME_AFTER_FRAMES` (600 drawn frames) clears `loading`, so the name shows until the dial arrives. A brand without a dial, or whose dial fails, shows its name. The zone is laid out by the dial file's size (`Images::source_size`), not the smaller texture's. Tools load a dial in one call with `LogoIndex::load_dial`, and `preview-export` shows TJX's own logo unless `--car ORDINAL` picks a car (0 for the custom name) or `--logo-zone` another choice.

## 10. Check your work

| Tool | What it gives |
|---|---|
| `cargo run --release -p preview-export -- --cluster <Theme>` | one cluster's review set in `mockups/<Theme>/`: 4 states per view at 4K, 1:1 crops, the cockpit composite over the reference photo with the scrim, the 60-frame sequence (idle → redline strobe → gear change) with GPU p50 / p99, and `index.html` with the badges |
| `cargo run --release -p preview-export` | `mockups/kit/<Theme>/<state>.png` (4K over OLED black), `<state>_crop.png` (1:1 cluster), `_thumbs/` (box-downsampled 960x540), `index.html` with measured badges: GPU ms, CPU ms, draws, instances, colour budget (base hue ≥ 80%, white ≤ 15%, red ≤ 5%), transparent outside |
| `cargo test -p fh6-clusters <snake_name>` | that cluster's golden test: every view and review state against `tests/golden/images/<Theme>[_hood]_<state>.png` (OKLab ΔE > 3 on at most 0.5% of pixels). Writing them has its own page, [goldens.md](../goldens.md): on lavapipe only; review the PNGs before committing. `--test golden_images` runs all 74 |
| `cargo run --release -p bench-render -- --frames 600` | CPU and GPU per scenario at 4K |
| `FH6_WheelDash --demo --cluster <Theme> --stats` | the live overlay with synthetic telemetry, that cluster forced in every view, and latency/CPU lines |
| `web-preview` | the same cluster in a browser (WebGPU) |

## 11. Rules that keep the budget

- Budget per cluster: under 0.5 ms GPU at 4K, and keep `update` + `draw` well under 0.1 ms CPU.
- No heap allocation in `update` or `draw`: keep point arrays in your struct or on the stack, format numbers with `p.number`, clone strings only when they change (`clone_from`). The arena never grows after the first frame (tested).
- Fewer passes = less host CPU in wgpu (each render pass costs about 15–20 µs between recording, `finish` and `submit`): every `glass` layer adds a backdrop copy and three blur passes; bloom is one compute pass for its whole pyramid. Use one glass layer and group bloom draws.
- A glass draw under a clip with an axis-aligned transform rasterises only the clip (plus one pixel for its anti-aliased edge), and its optics still come from the whole shape, so the picture inside the clip is unchanged. A big lens whose visible effect is in its rim band can be drawn once per band, each band under its own clip snapped to device pixels, and costs only the bands; the middle can be left out, or drawn under its own clip. Adjacent clips must abut exactly, or the seam is drawn twice.
- Group draws by blend mode and image; a change starts a new draw call.
- Strobes only on the shift strip (≤ 42 px tall), 10 Hz max; honour `limiter_style` (the 2 Hz breath for Breath, steady at the full lamp level for Steady; `Strobe::limiter_light`), or at least `reduced_flash`. The strobing piece keys on `signals.limiter_light_on(limiter_style)`; everything else that changes on the limiter keys on `signals.limiter_held`, or it flickers when an engine bounces off its limiter. The shift look is `rpm >= shift_rpm` with its hysteresis, or `signals.shift_look_holds()`: a deep bounce drops under the shift point, and without it the strip falls back to its build-up colours eight times a second. Light that shows the revs (a ribbon's head, the outermost lit ring) reads `signals.light_rpm()`, which stays at the peak of the bounce; figures and pointers read `signals.rpm`. All of it ends on the frame the revs fall more than a bounce (`BOUNCE_DEPTH`, 10%) under the limiter. Test it with `no_gpu::assert_holds_through_a_bounce` and `no_gpu::assert_rev_light_stays_through_a_bounce`; `preview-export --cluster <Name> --revs-motion` renders the bounce (`revs_motion/bounce`).
- Hide is the host's job: never draw "hidden" states yourself.

## 12. Shared components (`fh6-clusters::common`)

Every family composes these instead of re-drawing the same instrument. Each keeps its own animation state (`update`), draws with the kit (`draw`), never allocates after `new`, and takes every colour from the palette. They are shared files: a cluster chat uses them and does not edit them. If one needs a change, say so in your handover. Component shots are written by `cargo test -p fh6-clusters --test component_<group>` to `target/component-shots/`.

| Module | Main types | Use it for |
|---|---|---|
| `scaffold` | `Scaffold` | the placeholder every unbuilt catalog cluster draws (title, family, shift strip, gear, speed, rpm) |
| `glass_plate` | `squircle`, `squircle_point`, `GlassPlate` (`Regular` / `Clear` / `Tinted`), `dimming_pad`, `legibility_halo` | a Liquid Glass slab with the virtual light, the 200 ms materialise ramp, palette-driven rims; the pad under a hero glyph; the hood halo over a bright bonnet |
| `ribbon` | `PathRibbon`, `RibbonStyle` | a tapered light ribbon along an arch or a squircle rim, drawn in chunks (cheap), with a meniscus bead |
| `shift` + `mod.rs` | `ShiftLights`, `PodShape`, `PodStyle`, `draw_pod`, `LimiterCue`, `draw_rail` | outside-in shift lights (odd or even counts) as a strip, at arbitrary centres (`draw_at`) or on an arc; the 10 Hz limiter strobe; a steady limiter ramp for the non-strobing cue |
| `hero_gear` | `HeroGear` (+ `GearGlyph`) | the rank-1 gear with state colours: a new gear stands whole and in its place on its first frame |
| `speed` | `TabularSpeed` (+ `SpeedReadout`) | 3 fixed cells, the 0.6 hysteresis, optional ghost 8s, the unit label |
| `label` | `micro_label`, `shy`, `metric`, `logo_zone` (`LogoVariant`) | rank-5 labels and the car logo / custom-name zone |
| `face_light` | `supported`, `chosen`, `print`, `metal`, `ground` | the driver's Face light (config `FaceLight`: Real, Dim or Dark) for a recreation dash whose still print or metal is over the 0.20 house cap: read `chosen(input.config, theme)` in `update` and draw each still part at its helper's level, never a Dim or Dark number of your own; live light never changes with it |
| `tach` | `TachArc`, `TachBar`, `TachChevron`, `LimiterCue`, `ChevronZones` | arc, segmented-bar and chevron tachs with the honest fill model (never shows revs the engine has not got) |
| `needle_dial` | `NeedleDial`, `DialConfig`, `DialScale`, `OperatingBand` | classic analog dials: face, numerals, needle, hub, lume, optional track mode and afterimages |
| `bezel` | `Bezel` (`BezelForm`, `BezelVariant`), `lit_rim`, `octagon` | machined and chamfered bezels lit by the virtual light |
| `adas_road` | `AdasRoad`, `AdasInput`, `curvature`, `ego_yaw` | the perspective ADAS road (κ = ω_y / V, slip, low-speed guards), lane dashes, traffic and blind-spot arcs |
| `gball` | `GBall`, `felt_force` | G meter on the `gBall` spring (felt force, not acceleration) |
| `tyre_slip` | `TyreSlipQuad`, `Corner` | 4-corner tyre slip; tyre slip is **not verified** in telemetry (see the pilot's lessons) |
| `signed_bar` | `SignedBar` | bipolar bars (G, yaw rate, pedal overlap) |
| `race` | `AlarmLamp`, `AlarmColumn`, `DataTile`, `draw_fixed` | race-dash alarm lamps and fixed-point data tiles without allocation |
| `seg7` | `Seg7Digit`, `Seg7Number`, `Seg7Geometry`, `draw_speed` | VFD / LCD seven-segment numerals with phosphor, emission and ghosting |
| `liquid` | `LiquidSurface`, `LiquidChannel`, `LiquidMetal`, `Droplets`, `Underlay` | liquid-metal pools and channels with slosh from G, meniscus and droplets; an optional Phase 6 flipbook or live fluid underlay |

**Rendered hardware (asset-forge hero library).** The components above draw live data. The physical parts under them (bezels, dial faces, hub wells, needles, crystals, housings, leather hoods, LED caps) come from `tools/asset-forge/src/hero/` as Blender renders, not as vectors with a texture tint:

- `Frame::envelope(&frame::COCKPIT)` (or `HOOD`) renders pixel-exact in local 4K px, so a plate is drawn with `ImagePaint { rect }` where `rect` is the frame's rect, at full strength (`BlendMode::Normal`, straight alpha premultiplied on load).
- Draw order: hardware plate → live vectors (ticks, numerals, digits, bars) → needle sprite (`Frame::square`, pointing up, pivot at the centre; rotate it, add a soft offset shadow) → glass layer (crystals rendered alone: reflections only).
- The kit has no normal-map relighting yet, so the plate comes as `beauty_0/1/2.png` at key azimuths −135°, −160°, −110°: crossfade them by `VirtualLight` azimuth. `normal.png`, `height.png`, `ao.png`, `rmh.png` and `emission.png` ship alongside for a future lit-sprite pass and for night glow (Add).
- Proof and reference: `cargo run --release -p asset-forge -- hero-demo` (PorscheAnalog hardware) writes `docs/handover-shots/asset-pipeline-v2-*.png`. Skills: `blender-hero-assets`, `comfyui-hero-textures`.

## 13. Lessons from the pilot

The Liquid Glass pilot (`clusters/liquid_glass/`, its `README.md`, `RESEARCH.md` and `HANDOVER.md`) was rebuilt on 2026-11-27 on optical glass, and it is the reference for module shape and for glass. What it taught:

- **Module shape.** One `Geom` table per view at the top of `mod.rs` (every size and position in local 4K px, with each glass piece's rise and base), a `Faces` struct resolved once in `new()`, and state that is only springs, tweens, shared components and this frame's materials. Unit tests keep the table inside `layout.envelope` and check what matters: clearances between pieces, that numerals sit where their lens tilts less than 22°, and that motion (the upshift ripple) never moves a numeral by more than half a pixel.
- **Clear glass on black shows only its edges.** It is seen where an edge mirrors a light (dark-field lighting), so the studio is a horizon ring plus thin strips (`docs/specs/optics.md` §7), and the light lives under the glass. A dome is a real lens: it magnifies what is under its middle, which makes a numeral read as being *in* the glass.
- **Brightness follows the rank.** Numerals sit under glass with no hue lean (`absorption` from the token clarity only), so white stays white through 100 px of sapphire. The rev ribbon burns at half strength with a full-strength head; a bright bar otherwise outshines the gear. The key light's glint is kept dimmer than the numeral under it.
- **Keep segmented light opaque.** Overlapping translucent segments show as brighter dots at every joint. Scale the light with `Color::intensity` (coverage kept) instead of `fade`, and joints vanish.
- **`p.glow` stops at 3 sigma.** On OLED black the cut edge shows as a faint square after sRGB encoding (1% linear light encodes to about 10%). For a halo on black, fill a circle with a radial gradient that ends at zero.
- **Long paths cost GPU.** A `Shape::Polyline` evaluates every segment over its whole bounding box. Use `Shape::arc` (its bounds are now tight) or `PathRibbon`, or chunks of at most 8 segments.
- **Alphas are linear, the compositor is not.** The kit blends in linear light inside a frame, but the resolve hands DWM the colour up to its alpha as coverage, and DWM blends encoded values. Over something opaque in your own frame (a core, a backing) a faint fill adds linearly: a 3% ink fill shows as about 19% grey, and a 50% black overlay barely darkens. Drawn on nothing, coverage counts in encoded space: a label at 22% alpha shows at about 3% luminance instead of 19%. So dim text and lights that sit on nothing by their light (`Color::intensity`, coverage kept), as the pilot's `static_ink` does, and keep alpha for soft edges, glows and a core that must read black (0.9+). Optical glass already corrects for this (optics.md §8). Probe the plain render (`visual-review probe` on `<state>.png`): the maths of your own colours will not show it, and neither will the cockpit composite, which draws the photo and the scrim in the same frame, so partial coverage blends linearly there.
- **Strobe on the strip's own clock.** `ShiftLights::update` strobes on the time it is given. Given the app's clock, the strip can land on its dark phase on the very frame the shift point comes (the pilot's sequence went dark for 50 ms at frame 27). The pilot passes the time since the shift point (its `Strip` keeps that clock), so the strobe starts lit, and its dark phase keeps a fifth of the light so a still of the limiter does not look like idle.
- **Faces rasterise on first use.** The pack has static weights plus variable families at the `wght` instances `fonts.json` lists (300 / 400 / 500 / 600 when it lists none; `find` returns the nearest). Start from your category's type set (`docs/design/fonts.md`). Resolve faces once with `setup.fonts.find(family, weight, italic).unwrap_or(role)`. If `input.fonts.display` differs from the display role seen in `new()`, the user chose a font: use it for numerals. Labels and units are at least 22 px tall (about 16 arcminutes from 1.5 m).
- **Telemetry honesty.** Tyre slip, suspension, pitch / roll, fuel, laps and torque are not verified against `tests/golden/packets`. The pilot uses body slip (`Signals::slip_deg`, from velocity) for grip.
- **Trip figures.** Distance, driving time, average speed and peak power come from `Signals::trip` (`fh6_core::trip`). Never sum them in a dash: a dash is built again on every camera change and sees no packet while it is hidden, and the receive thread counts them all. A new car starts a new trip, and `trip.distance_m == 0.0` is a car that has not moved yet. A review shows one fixed trip (`review::TRIP_SO_FAR`).
- **Assets.** SDXL does not draw physical phenomena: its caustic did not tile and was not a caustic, so the pilot ray traces it in its recipe. ComfyUI is good for the studio panorama that Blender puts on the cyclorama; soften it before baking, or its thin lights read as scratches in a rim.
- **Timing.** `preview-export` reports the median of five frames per shot, because the first use of a 4K texture can cost one frame several milliseconds.
- **Review.** `preview-export --cluster <Name>` (crops, cockpit composite, 60-frame sequence, GPU p50 / p99) and the goldens, then the fixed closing review in `program/phases/07-cluster-factory/CLUSTER_PROMPT.md` and `docs/DESIGN_BAR.md`, walked by the thread itself with `fh6-visual-review` (its `visual-review` tool, its `cold-reviewer` agent once per review point as the one independent reviewer, and `design:design-critique` and `design:accessibility-review` as second opinions), `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, and `rust-review`, as findings and `yes` / `no` / `NOT ASSESSED` answers only. No scores and no review rounds that run until a reviewer passes (TJX, 2026-11-27).
