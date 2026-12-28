# LiquidGlass: skills, Blender plan and motion plan

What to load at each step of the rework, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| The one board round | `kit-and-prebuild-reuse-gate`, `driver-glance-and-motion-audit`, `penpot` MCP on one writer | Everything in item 1 of TASK.md goes into one R0 request. Glass on the board is an `OpticalGlass` render at the board's own sizes, never a drawn rim (`D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md`) |
| The one studio render | `film-grade-hardware`, `blender-hero-assets` | The table below. The glass ball in film still 06 is the bar for the shape of a light: each arc fades at both ends round a narrow core. Its rim is only 0.005 bright, so stretch the still before you compare |
| Studio plate | `comfyui-hero-textures` | Only if the fade to 56 degrees leaves a streak. Soft use only; no stand, truss or lamp that can be read as a line |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`: `Geom`, `Strip`, `draw_rev`, `draw_glass`, `draw_foot` |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` | Plain render and cockpit composite both; held shift, held limiter, top gear, gear 10, a white bonnet in the hood view |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-liquid-glass. This dash never had a panel |

## Blender plan

The dash has no metal hardware. Its glass is drawn live by `fh6_kit::OpticalGlass`; Blender makes the studio that the glass mirrors, and one set of true drops to compare with. Recipe `tools/asset-forge/src/recipes/liquid_glass.rs`, constant `STUDIO`: Cycles, six cube faces of 4096 px, 256 samples, seed 77301, baked to `studio_env.png`. The rows run from the panel up through the glass, then the lights. Sizes are the cockpit's; all glass is polished sapphire, n 1.768, with no coating.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Housing panel | black cover glass, one reflection of 5 to 6% | graded edge catch, 0 within the upper third | none | concept only, owned by Orchestrator · Scrim & dash fit | the drops' glow is mirrored low, and no digit can be read in it |
| Light in the rod | a column of lit liquid in the primary colour | proposal: 8 px wide under the 34 px rod, at most 0.50 until the shift zone | `liquid_light.png`, the caustic of a rippled water surface, ray traced in Rust, seed 77101, 12% of the light | built 16 px wide, so it fills the rod; the tile clips to white with stepped edges at 3x (F31) | a clear wall on each side; smooth cusps, no rings in the darks |
| Rod | half-round sapphire rod, round ends | rise 11, base 5; its rim line is 0.6 px wide | none | built 22 px wide; the new one is 34 px, rise 17, base 8 | an unbroken rim line; black between the marks where the rod is empty |
| Bead | sapphire dome, radius 20, base 8, on the rod by a 6 px blend | enlarges 2.6 times: it shows only the middle 17 px under it | none | built; proposal: one for each half | its front edge is the reading |
| Gear dome | sapphire dome, rise 72 over radius 160, base 24 | enlarges 1.13 times; the key's arc lies 115 px from the centre, its second image 129 px out on the other side | none | built | round in every state; no glint brighter than the numeral |
| Speed and info drops | sapphire domes, rise 30 and 24, base 20 | cylinder lenses: 1.09 and 1.10 times in height only | none | built as pills. Proposal: a group of three `Piece::capsule`s on one axis, half lengths 152, 80 and 0, radii 66, 68 and 72, blend 20: the sides bow 20 px and their normal turns up to 12 degrees (computed) | a highlight that runs out along the side |
| G lens | sapphire dome, rise 26 over radius 52, base 12 | enlarges 1.19 times | none | built | its point of light is the brightest thing in it |
| Necks | sapphire, one `Piece::capsule` each, half width 14, blend 10 | a waist with one rim | none | proposal; today the three drops blend whole, over 56 px | the gear dome within 2 px of round beyond 20 degrees |
| Key strip | emissive card, 74 x 9 degrees, radiance 8 | proposal: fade the outer 30% of both ends and one long side; core at most 6 | none | built with the same thin soft border all round: cut ends on the gear dome, and 0.457 on the glass where the cap is 0.35 | the highlight fades out on the glass: a narrow core in a wide soft glow |
| Far strip | emissive card, 105 x 7 degrees, radiance 4.7 | to build: the second glint, with the key's length, taper and colour at about three quarters of its light | none | built; it already falls 131 px out on the gear dome, where that image belongs | a softer key on the far side, upside down |
| Horizon ring | 0 to 9 degrees, radiance 0.9 to 5.9 towards the key | proposal: the key side at most 5, for the same cap | none | built; 0.062 to 0.412 round the gear dome. The capsules' rims are even because their sides are straight, not because of the ring | at least 5 times from dark to bright round every drop |
| Cyclorama | dark studio at radiance 0.3 | cleared within 44 degrees of the viewer; proposal: fade the plate, not the strips, out to 56 degrees | ComfyUI panorama, seed 77203, 4096 x 2048, softened | built; its stands and lights show as streaks at the upper right of every drop | no streak in the rim band at 3x |
| True drops, for comparison only | `mat::sapphire()` with `ior` 1.768 and `film_nm` 0: the library's own has an anti-reflection film | one gear dome, one bowed drop, one rod with its light and a neck, at their real heights over black glass, in the light of `STUDIO` | none | proposal: `Part::lathe` for the dome, `Part::mesh` for the rest, in the same job as the studio | our kit render beside it at one size: the same glints in the same places |

## Motion plan

Values are those in `mod.rs` on `main` unless marked "proposal".

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rod fill and bead | rpm with its rate | a 60 rpm backlash, then the token ribbon spring, 0.070 s, damping 0.9, with feed-forward | kit arc, meniscus of 6 px round the bead | built; the bead read about 250 rpm above the engine at the top of the review pull, and its glass ends 130 rpm ahead of its centre |
| Mirrored rod | the same value | both halves from one value; the front edge of each bead is the value and never passes the data (copy the clamp of `approach` in `common/tach.rs`; it is private there); they meet at `shift_rpm` | one `Piece::arc`, two `Piece::circle`s in separate groups until the shift point | proposal, item 1 |
| Limiter neck | rpm from `shift_rpm`, then `limiter_held` | clear and dark while it grows down from the crown. On the limiter it closes as real drops join: half width 14 px times the square root of t / 35 ms, the clock one frame ahead, so 69% on the first 60 Hz frame and 98% on the second. It opens again 0.5 s after the last limiter frame, at once on an upshift (note to RL13, 2026-12-22) | its own `Piece::capsule`, the light under it | proposal. The square root is equation 30 of [Eggers, Lister and Stone](https://ar5iv.arxiv.org/html/physics/9903017); 35 ms is that law for a water drop of 14 px, 4.4 mm on the panel (computed with a factor of 1, which the paper leaves open) |
| Limiter light | `Signals::limiter_light_on(style)` | Strobe starts lit and switches between 1 and 0 at 10 Hz on the cut. Breath (2 Hz, 0.6–1) and Steady (1) continue through the hold. | Two white cores over the gear on `main`. The other 14 cabochons hold red. | `common::shift::LimiterLamps`, PR 231. The single neck and 0.2 light floor are proposals. |
| Gear | `gear` | whole and in its place on its first frame | `HeroGear` | built |
| Upshift ripple | upshift | 0.42 s; starts after 24% of it, at 0.90 of the radius, 0.6 px high, 28 px wave | `Ripple` on the gear dome | built; none for gear 10 or in reduced flash |
| Lap of light, lens swell | upshift | one lap in 0.42 s; the dome rises 15% | arc under the rim | built. Proposal: keep the ripple and drop one of these two |
| Braking necks | longitudinal g, 0.2 to 0.75 | the token slosh spring, 0.62 s, damping 0.35, drives the length of each neck; a neck that touches opens by the square root above; the drops keep their shape | one `Piece::capsule` a side | built as a smooth union of the three whole drops: the gear lens turns into a lemon with a double rim (F27). The necks are a proposal |
| Studio light | lateral g; longitudinal g | up to 25 degrees at 1.5 g, critical spring 0.150 s; the key leans 6 degrees per g | `VirtualLight`, `aim_studio` | built; a few degrees of swing switch the whole line on a capsule's straight side. On a bowed side it slides |
| G point | felt g; body slip 3 to 18 degrees | 1.5 g is half the lens radius, the token G-ball spring; focus smoothed over 0.12 s | point that opens to a ring | built |
| Liquid light | rpm | 90 px/s at the limiter, wraps at 2048 px | tile offset | built on a clock: it flows at a held rpm, and `animating()` has no term for it. Proposal: move it px for px with the bead, as liquid in a tube moves only when its level does |
| Digits | raw values | held: speed 0.6, rpm 100, power 3 hp or 1%, boost 0.3 psi | `TabularSpeed`, `Hysteresis` | built |
| Showing | race on | 200 ms, thickness only; hides in one frame | `materialize` | built |

### Private one-rod studies

R3 uses `cockpit.svg` and `hood.svg` in `r3` (blue) and `r3red` (Porsche). The view folders contain `shift.svg`, `limit.svg` and `trough.svg`. Match shift to `h1_shift_held.png` and both limiter phases to `h2_limiter_held.png` from `7b2a3ed1`. Add `hood_` to the PNG names for hood. These are private inputs.

The isolated insert uses `iso1` for cockpit and `iso2` for hood. Candidate F changes only the hood insert (`F` blue, `Fred` Porsche). Use `peak.svg`, `floor.svg` and `off.svg` for full light, 20% and a diagnostic with the white drive disabled. Keep the red contact on in all three. Compare against R3’s `original_off.svg` in `iso1`.

Check the 48 × 12 band beside the gear with `visual-review glance`. Use `--zone adjacent:1896,1596,48,12:3.0` on hood and `--zone adjacent:1896,1613,48,12:3.0` in cockpit. For the held check, `visual-review flash` read 62 consecutive 264 × 112 crops per style at 60 Hz on a fixed fifth-gear background. Repeat on the full moving display before judging the flash.

## Reuse

- In this module, for siblings too: `studio_glass`, `aim_studio`, `load_studio`, `static_ink`, `backlash`, `upshift_ripple`.
- `common::HeroGear` (with `snap`), `TabularSpeed`, `VirtualLight`, `ShiftLights` for its latch, `LimiterCue`, `LogoZone`.
- On the CPU, for seen sizes and tests: `fh6_kit::shape::blob_distance` (the outline of a group) and `fh6_kit::optics::contact_image_radius` (what a lens shows at a radius).
- VernierLoupe's branch `claude/dash-vernier_loupe` has `tools/asset-forge/src/hero/studio.rs`, helpers for a glass studio: compare before you change `STUDIO`.
- OSD and VisionSpatialGlass use this dash's studio glass and `studio_env.png`. A new studio changes both, so warn their orchestrators first.

## Commands

Run scoped tests from the repository root. Check [TASK item 3](TASK.md#3-code-in-one-pass) for hosted checks and verify the revision of each tool before using it.

```
cargo test -p fh6-clusters --lib liquid_glass
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters liquid_glass build --set liquid_glass
cargo run --release -p preview-export -- --cluster LiquidGlass --out D:\FH6\dashes\liquid_glass\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\LiquidGlass\held_sequence --frames 45-71
```

## Gaps

- `OpticalGlass` has one reflection, from the top, and no light close to the piece. The far strip stands in for the second one, without a kit change ([TASK.md](TASK.md), item 2).
- The kit's outlines are a disc, a rounded rectangle, a capsule and an arc band. A bowed drop is therefore a group of three: measure its GPU cost on the first build.
- The hero library on `main` has no environment rig with six cameras, so the studio stays a constant in the recipe. The recipe also copies its masters to a Drive path of its own (`MASTERS`); `--masters` writes to the FH6 drive.
- `common::HeroGear` does not fit a two-character gear; gear 10 has never been rendered here (F11).
