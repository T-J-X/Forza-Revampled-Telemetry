# HarmonographDrive: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `kit-and-prebuild-reuse-gate`, `fh6-visual-review` | The tuned figure of every gear, then gimbal, rods and weights traced on the Newton photo at 4x. `visual-review glance` for every printed size |
| ComfyUI plate | `comfyui-hero-textures` | The studio panorama that brass, steel and glass mirror: a dark workshop with tall windows, 4096 px (yes from Lead · Design, 2026-12-22). The figure is never generated: it is computed |
| Machine | `film-grade-hardware`, `blender-hero-assets` | The table below, one lit scene for both layouts |
| Code | `rust-best-practices`, `instrument-motion` | The figure, its tuning, the ratio learner and the slip turn in files without a `Painter`, tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Two channels say the same; the figure does not turn under grip while the throttle moves; only the two end pieces strobe; brass under the caps |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-psychedelic |

## Blender plan

Nothing is rendered in Blender yet. The chat's first look test waits for the 3070 (2026-12-22): light passes for polished brass and six trials of the studio panorama. The board paints its metal in the generator, with brass and iron sampled on the Newton photo; the sizes below are its cockpit layout. Cycles, orthographic, at least 256 samples, rendered at twice its size and box-filtered. Hero key plus four large soft lights at 30 degrees all round, three keys (-160, -135, -110 degrees). The parts stand in the order of their layers, the deepest first.

"Lacquered brass" in the table is one material: `mat::polished([0.910, 0.778, 0.423])` with `.rough(0.15)` to `0.20`, `.set("coat", 1.0)`, `.set("coat_rough", 0.08)` and `.set("coat_tint", [1.0, 0.70, 0.39])`. The base is bare brass ([physicallybased.info](https://physicallybased.info/)); the tint is the step from it to the light band on Newton's rods (measured on photo 04). Roughness and coat are start values. The chat's scripts give the metal itself the photo's colour, linear 0.90, 0.515, 0.150: put both on the first test and judge them beside the photo.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Scale crescents, two | `mat::piano_black`, radius 184 to 235 px; the kit prints the numerals | a thin lit outer edge, no sheen across the print | none | to model | a black plate with an edge, print untouched |
| Channels, two | machined steel U-section, `mat::brushed` along the arc, radius 170, 22 px wide, floor near black; a clear window over the last 24 px before the limiter mark | the far wall catches light, the near wall is dark; the floor takes the fill's light | none | to model | a groove with depth, light inside it |
| Spokes, three to a bob | polished steel pins, 12 px | one glint along the pin, a contact shadow at both ends | none | to model | they carry the channel |
| Rail | lacquered brass tube, 16 px, ball ends and end blocks | one light band under half its width, both edges 4 to 10 times darker, unbroken | faint lengthwise polish marks | to model | round metal; the band's red, green and blue near 1 : 0.6 : 0.18 |
| Rods, two | lacquered brass, 20 to 32 px wide, running on at least 40 px below the bobs | the same band; the shadow of each weight and bob on it | turned ring marks at an even step, a dark line with a lit lip | to model; board and look test have 11 px, ending at the bob: asked (TASK.md) | band, dark edges, rings, the stub below |
| Gimbals, two, at the rail | black lacquered iron ring on four brass points, on a brass flange, about four rod widths wide | small sharp glints on the black; contact shadow on the rail | none | to model; the board has a block with one screw: asked (TASK.md) | two crossed axes you can point at |
| Sliding weights, two | slotted iron in satin black (`mat::enamel`), five to eight rod widths wide; brass thumbscrew, `mat::knurled` | a soft window on the black, the chamfer lit on the light's side | none | to model; r3.1 has 58 x 28 px | a slot, a screw head, a shadow on the rod |
| Bob rims | turned brass, radius 136: a knurled outer edge, `mat::spun` .24, a `mat::polished` lip | lip, dark ledge, bright land, wall; brightest at least 7 times the darkest | none | to model; r3.1's left rim holds the brightest glint, 0.349 | two opposite highlights that fan out, none over 0.35 |
| Lamp ring | a frosted glass tube, 7 px, in a groove under the dome at radius 109 | its own emission pass, drawn additively; the brass wall beside it takes its light | none | to render | a lit tube with depth, no flat ring |
| Bob glass | shallow dome, clear | one soft window high on the left, thin bright edge; no arc drawn on it | none | to render as its own pass | glass over a dark well, digits untouched |
| Card | plain dark glass, 640 x 404, no soot (Lead · Design) | one soft window that ends before the edge; two lit glass edges with a black line between | none | to model | gloss over black, thickness at the edge |
| Card clips, two | sprung brass from the maker's plate, a knurled screw in each | bright bevel at the top, dark at the foot; their shadow on the glass | none | to model; r3.1's two feet on the lower edge hold nothing | clips that press on the glass |
| Maker's plate | brass frame round black lacquer, 400 x 62 px, a screw at each end; no brand in the plate | lit bevel, two screw heads | the current car's logo, drawn by the kit in 348 x 44 px | to model | the Porsche wordmark, a round badge and the name TJX |
| Pen | a point of light; a hardened steel point on a thin arm is optional | one glint at the point | none | optional | it stands at the end of the line |

The compact layout has its own sizes (bobs of radius 160, card 400 x 408) and comes out of the same scene. A second bob set in steel is on the work list of 2026-12-08. Baked highlights stay at 0.35 or less, their p95 at 0.20 or less.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Channel fill | `rpm`, `rpm_rate` | token `ribbon`, 0.070 s, damping 0.9, feed-forward; rests on the limiter's peak | arc in the groove, one value for both sides | board |
| Lamp rings | `shift_rpm`, `limiter_held` | 0 to 40% from 0.8 of the shift point, 100% on the shift's own frame, 60% on the limiter; steady, decay 25 ms. In code the rings, the channels and the figure read `limiter_held` (on `main` since 2026-12-22), with no timer or threshold of the dash's own, or a 264 px ring steps with the bounce | additive sprite | board r3.1 |
| End pieces of the channels | `on_limiter` (on at .985 of the limiter, off at .975) | `Strobe::LIMITER` with `StrobeClock`: 10 Hz, white-hot, lit on frame 1. Reduced flash: `Strobe::breath`, 2 Hz, 40% deep. Steady mode: lit. The dark half is as dark as the piece was before the limiter (0.009 on r3.3) | the last 14 to 24 px before the limiter mark, 31 x 28 px with the glow | board r3.3 |
| Turn of the figure | driven wheels' slip `s` | `dp/dt = 2 pi s / (0.10 q)`, dead band 1.5%, clamp 0.30. The picture turns by 360 / (p + q) degrees a second at 10% slip, 360 / (p - q) in reverse: one point a second, three at the clamp. Forward in wheelspin, back in lock-up | the finished points turned with `Painter::rotate_about`, nothing computed again | research 4.3; r3.1 lacks the division by q |
| New figure on a gear change | `gear` | the old fades in 0.08 s; the new is drawn from outside in over 0.20 s, even in `t`: about three turns a frame at 60 Hz. The numeral is there on frame 1 | the first n of its points | board r3.1 |
| Pen's light | the figure being drawn | at the last point uncovered, then at rest in the eye; an open ring in neutral | a small glow | the passed board has it at the outer end: asked (TASK.md) |
| Eye of the figure | `throttle` | what is left of the radius when the pen stops: 15% at lift, 30% in the middle, 45% at full throttle, on the token `slow`; one fifth air drag (1.6 over the card), four fifths dry friction | the points' radii only; the outer end stays | board r3.3, yes |
| Light behind the line | time since the stroke | down to 60% in 6 s, to 20% after 20 s parked, then still (r2's request) | colour, not alpha: a crossing stays level | board |
| Trail | slip while it turns; `clutch` over 0.05 with slip over 2% widens the line | five fading ghosts of the newest 35% of the line, spread over 16% of one lobe | the same points, turned back | board r3.3, yes |
| Left weight | `gear` | slides with the new figure to max(30, 113 ÷ max(k, 1)) px under the rail; the right one stands at 113 | sprite | yes from Lead · Design |
| Light on the brass | `g_lat` | `VirtualLight`, 25 degrees at 1.5 g, 0.150 s | cross-fade of three keys | to build |
| First draw | the first race start | the figure draws in 0.4 s; the digits are live from frame 1 | as on a gear change | board |

In the air (all suspension under 0.05) the figure holds. After a gap of 0.09 s or more it snaps. The bobs do not swing with G: 2 degrees on a rod of 300 px slides the rim 10 px off its digits (computed), and the readings stay still.

## Reuse

- The figure: `Shape::Polyline` in pieces of 4 to 8 segments, because the kit tests every segment over the whole box. At the board's size a figure takes 1,210 points (4th) to 4,942 (1st) for a chord error of 0.15 px, and the live line with its five ghosts at most 13,050 of the frame's 16,384; nine full copies do not fit (`RESEARCH.md` 4.6 on the branch). Not measured: the GPU time, and whether joints show between half-transparent pieces. Step two phasors by multiplication; no sine per point.
- `common::ribbon::PathRibbon` makes arches and squircle rims only: a channel, not the figure. `common::tach::TachArc` for the fill; `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::label`; `fh6_kit::{LogoZone, Hysteresis, Strobe, StrobeClock}`.
- `mat::{polished, spun, brushed, piano_black, enamel, knurled, glass}` and `Part::{extrude, lathe, bezel, dome, mesh}` of the hero library. `extrude` with its bevel at half the width should give the half-round of rail and rods (not tried yet); gimbals and clips need `mesh`.

## Commands

```
cargo test -p fh6-clusters harmonograph_drive
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters harmonograph_drive build --set harmonograph_drive
cargo run --release -p preview-export -- --cluster HarmonographDrive --out D:\FH6\dashes\harmonograph_drive\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\HarmonographDrive\held_sequence --frames 45-71
cargo run --release -p visual-review -- diff <lit frame> <dark frame> --delta 12 --anchor cockpit --region X,Y,W,H
```

## Gaps

- The hero library's metals (`hero/mat.rs`) have gold, copper, steel and others, but no brass: this dash's recipe sets the colour above.
- `img::cap_highlights` is in commit 2e3b1a14, not on `main`.
- `RESEARCH.md` has no section "Housing in the wheel delete", and its table 4.5 still calls 6th gear an ellipse.
- r3.1's frames mix the GT3's rev limits with the GR86's gear ratios. The GT3's own ratios are not in our records.
- The book of the benchmark's own makers (Newton & Co., 1909) is online as [a scan of more than 10 MB](https://math.ucr.edu/home/baez/harmonograph/Harmonic_Vibrations.pdf). Nobody has read it for this dash yet.
