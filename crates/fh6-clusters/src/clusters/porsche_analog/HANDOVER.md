# HANDOVER: Cluster · Porsche Analog (catalog row 7, ★ Classic Analog pattern-setter)

**Chat / branch:** PorscheAnalog cluster chat, `claude/cluster-porscheanalog-370f1b`  **Date:** 2026-11-23  **Result:** ✅ built and verified; critique clean pass, 9/10

## Exit criteria (`CLUSTER_PROMPT.md`)
| Criterion | Met? | Evidence |
|---|---|---|
| Design board has 4 states (per view) | ✅ | Penpot page `07 · PorscheAnalog` (page `b568ed3f-64cd-806f-8008-fd946dce7013`) with four 3840×2160 boards and the cockpit binnacle guide: `01_idle` `b568ed3f-64cd-806f-8008-fd946df67f24`, `02_mid_cruise` `b568ed3f-64cd-806f-8008-fd946ee9892c`, `03_redline_strobe` `b568ed3f-64cd-806f-8008-fd946f74f160`, `04_drift_braking` `b568ed3f-64cd-806f-8008-fd946ff7365f`. Drawn from the zone table (vector SVG import), exported and compared with the renders: geometry, needle angles, red sector and crest match. Plus the HTML board `mockups/PorscheAnalog/index.html`. Cockpit only (the catalog lists no hood view). |
| Module complete, no TODOs, goldens pass | ✅ | `mod.rs` (zone table, `Geom`, `Faces`, `Dyno`), `needle.rs` (hollow-hub dauphine); `cargo test -p fh6-clusters porsche_analog`: 11 unit tests + the golden test pass |
| 4K renders + 60-frame sequence | ✅ | `cargo run --release -p preview-export -- --cluster PorscheAnalog` → `mockups/PorscheAnalog/` |
| Live demo, GPU under 0.5 ms recorded | ✅ | `FH6_WheelDash --demo --cluster PorscheAnalog --stats --bench-seconds 60`: 60 s, stable; GPU numbers below |
| Critique passed, with notes | ✅ | five rounds with the `ui-ux-designer` agent: 6 → 7 → 8 → 8.5 → 9 (clean pass) |
| Handover written | ✅ | this file |

## What it is
A Porsche 992 **track** rev counter: the scale is rotated so the shift rpm stands at 12 o'clock (`NeedleDial` `DialMode::Track`), 0 rpm near 3 o'clock, the red 8–9 sector under the visor.
1. **Rank 1:** 15 jewels on a flat 760 × 38 visor (pitch 52, 728 px span), and the gear (Saira Condensed 700, cap 140) in a true-black R 96 sapphire hub lens that the needle orbits.
2. **Rank 2:** tabular speed (Saira Condensed 600, cap 100, 92% ink, centred by digit count, no ghost 8s) in the left satellite, 416 px from the gear, with a primary lume track pointer.
3. **Rank 3:** the dial face (numerals and majors at 66%, minors 35%) and the hollow-hub **dauphine** (`needle.rs`): root at the bearing ring, 14 → 17 px shoulder → point, two facets that swap by n·L, a 6 → 4 px primary lume insert in a 2 px keyline, a 3 px / σ 2 / 40% shadow away from the light, a 13% round counterweight inside R 128.
4. **Rank 4:** the right satellite: G-ball (felt force, reticle dimmed) with throttle (left) and brake (right) arcs.
5. **Rank 5:** brushed titanium bezels at half the shared ring's levels (satellites 40%), the Blender sunray face, the crest / Michroma name (56 px at R 165 in the dead quadrant).

Signature moments:
- **Plumb line:** the jewels fill outside-in from the needle's own rpm (0 ms attack), so the centre jewel on X = 1920 lights in the frame the needle stands vertical. That jewel is a second light on the needle only: its colour runs down the dauphine's ridge (additive, steady) while the facets keep their G split. On the way down the jewels take the raw rpm, so an upshift clears them in the frame the rpm drops.
- **Limiter:** only the visor strobes (10 Hz, 50%). The bearing ring is the one steady cue: 35% steel at rest, `warning` red in the same frame the jewels show stage 3, plus a σ 3 glow at the limiter. No bloom pass anywhere in the cluster.
- **Gear change:** the token glyph motion (feathered into the lens edge, R 87 → 95) and one 60% 90° arc that runs once round the bearing ring from 12 o'clock (260 ms).
- **Sweep:** on the first IsRaceOn 0 → 1 the needle sweeps to the limiter (350 ms) and back (300 ms); the jewels follow it.
- **Light:** lateral G swings the virtual light: bezel lobes, the needle facets, the sunray flash, the sapphire crescent and softbox, and a 2 px (hub) / −4 px (satellites) parallax.

## Verification output
```
cargo test -p fh6-clusters            # lib 179 passed (11 porsche_analog); golden_images 49 passed; component and other suites all ok
cargo test -p asset-forge             # 13 passed (incl. porsche_analog::normalise)
cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings   # Finished, no warnings
rustfmt --edition 2021 --check <this cluster's files and recipe>          # ok
cargo check --workspace               # Finished
cargo run --release -p preview-export -- --cluster PorscheAnalog
  01_idle 0.265 ms · 02_mid_cruise 0.268 ms · 03_redline_strobe 0.274 ms · 04_drift_braking 0.273 ms
  sequence: 60 frames, GPU p50 0.273 ms, p99 0.296 ms
```

## Renders
- `docs/handover-shots/cluster-porsche_analog-02_mid_cruise.png`, `-03_redline_strobe.png`, `-04_drift_braking.png` (1:1 crops)
- `docs/handover-shots/cluster-porsche_analog-limiter_off_phase.png` (sequence frame 29: strobe off, the steady red bearing ring and the plumb ridge)
- `docs/handover-shots/cluster-porsche_analog-cockpit.png` (over the cockpit photo with the scrim)
- Assets: `docs/handover-shots/cluster-porsche_analog-assets_before.png` (procedural fallback) vs `-assets_after.png` (both assets), drift state at 1:1

## Performance (RTX 3070 Ti Laptop, 3840 × 2160, `preview-export`)
| What | GPU |
|---|---|
| 60-frame sequence | p50 0.27 ms, p99 0.28–0.30 ms |
| States | idle 0.265, cruise 0.268, redline 0.274, drift 0.273 ms |

Five cluster chats shared the GPU during this work, so single runs vary by ±0.05 ms (one outlier read 1.06 ms and re-measured 0.49 ms at the time). Live bench (`--bench-seconds 60`, desktop, no game): stable, 3612 frames, the cluster's quad build p50 0.008 / p99 0.05 ms; host CPU per frame p50 1.02 ms (upload + record + submit 0.64 ms), the same pre-existing host cost the pilot recorded; p99 spikes (5 ms) came from the other chats' GPU work.

What it took to get under budget (useful for every Classic Analog sibling):
- The shared titanium ring draws about ten full-disc passes; drawing it through clip tiles that cover only its annulus (`tiled_bezel` / `tiled_annulus`: the kit trims quads to the clip) took the three rings from 0.21 to about 0.12 ms.
- Sunburst wedges and their striation tick rings are clipped to the wedge's bounds (0.03 ms saved).
- No bloom: the jewels use the shared pod optics with an analytic σ 5 glow instead of the bloom layer. The bloom pass was the only thing that pushed the strobe frames over 0.5 ms (0.51 → 0.35).
- Tried and reverted: tiling the `NeedleDial` face (its numerals repeat per tile; +0.045 ms).

## Assets (bespoke, `cargo run --release -p asset-forge -- build --set porsche_analog`)
| File | Tool | What it adds | Fallback |
|---|---|---|---|
| `assets/clusters/porsche_analog/sunray_face.png` (2048²) | Blender 5.3 Cycles, recipe `porsche_analog::SUNRAY_FACE`, seed 7301 | A real sunray finish: black-anodised metal, anisotropic 0.97 radial brushing, angular micro-striations (roughness 0.02–0.32 at 1400 per turn), grain bump, one small key at the rest light. Added over the tach face at ≤ 12% and rotated with the virtual light, so the narrow striated flash swings with lateral G. | `sunburst()` (two ±9° conic wedges + 24 striations) |
| `assets/clusters/porsche_analog/sapphire_reflection.png` (1024²) | ComfyUI SDXL base 1.0 + 4x-UltraSharp, `workflows/sdxl_plate.json`, seed 7303 (prompt in the recipe), post: black crush, normalise, γ 2.2, disc | The studio the domed sapphire reflects: curving softbox highlights in the lens's light-side crescent band (R 66–93, ±48°) at ≤ 10%, turning with the light; a crisp 50 × 16 softbox highlight sits on top. | fresnel ramp and 18/255 crescents only |

Rows are in `assets/clusters/porsche_analog/ASSETS.md` and the shared ledger. Before / after: see Renders. The first SDXL prompt (seed 7302) drew a lamp, not a reflection; the second (7303) is used.

## Critique
Independent `ui-ux-designer` agent on the 1:1 crops, cockpit composite and sequence, five rounds:
- **Round 1, 6/10:** hairline lance needle mostly hidden by the hub, every mark at the same white, titanium reading as knurled grey rings, broad sunburst smears, bloom spill at the limiter, jewels still lit after the upshift, gunsight G face, muddy band. → own hollow-hub dauphine, luminance ranks, dimmed titanium, narrow clipped sunburst, smaller tach for 23 px visor clearance, no ring/gear bloom, jewels on the raw rpm going down, dimmed reticle, lume band.
- **Round 2, 7/10:** the counterweight read as a second needle, the hub ring still glowed white, the gear clipped the ring on its slide, the crest crowded the hub, speed digits crowded the ticks. → 18 px paddle, red-only ring, gear clip, dead-quadrant crest, satellites R 176.
- **Round 3, 8/10, pass:** ring had to follow the jewels' stage in the same frame; hard gear clip edge. → ring keyed to the jewel stage, feathered lens edge.
- **Round 4, 8.5/10, clean pass within scope:** the sunray lobe too wide with lost striations; the lens reflection a smudge. → narrow striated Blender face, crescent-only reflection with a crisp softbox.
- **Round 5 (final):** see below.

**Round 5, final: 9/10, clean pass, beats the references within this cluster's scope.** The narrow striated Cycles flash reads as brushed metal at about 1:30 and 7:30 and holds the true-black face better than a printed sunburst; the dome reads as glass (crescent band and the softbox clear of the gear); the faceted dauphine, the steady red ring and the jewel-keyed cue were judged better than the stock 992.2 limiter treatment. "Nothing left to fix in this cluster." The last point depends on shared code (requests 1, 3, 4, 5 and 6 below): the magnified track wedge, a coloured strobe, grain-free titanium, a reticle-free G face and a profile-seeded band.

## My calls
- **Track mode, linear.** The brief's two-rate scale (shift → limiter magnified 4× into 12 → 1:30) needs a piecewise `DialScale` in the shared `NeedleDial`; this cluster uses the shared linear track face (shift at 12). The plumb-line moment works unchanged on it.
- **Shift rpm = the token / OSD shift point.** Car profiles have no shift, peak-torque or peak-power rpm, so the brief's "used only when the profile has a shift rpm" fallback to the symmetric face would never trigger; the track face always has the shift rpm from `Signals`.
- **Operating band learned, torque derived.** 64 bins of wide-open-throttle power per rpm, reset on a new car ordinal; torque per bin is `P / ω` from the verified power and rpm, so torque is not read from the (unverified) packet. The band therefore appears after the first full pull (sequence frames ≥ 28), not in the static states. It is drawn by this cluster (lume day at 35%, 5 px outside the ticks), not by `NeedleDial`'s 12% primary band, which read brown.
- **Right satellite = G + pedals, no lap chrono.** Lap fields are not decoded or verified.
- **No ghost 8s, no LFA ghosts.** Family rule for analog faces; the shared afterimage read as a scattered fan at the critique.
- **The hub ring's steady cue is `warning` red,** not the palette's shift colour: the family's shift role is white (`familyDefaults.classicAnalog.shift`), and a white ring read as a flashbulb. The jewels still use the shift role.
- **No scale legend ("1/min x1000").** The only needle-free area of a track face is the dead quadrant, and a legend there crowded the needle at the limiter.
- **Gear cap 140, not 200.** A cap-200 glyph does not fit the R 96 hollow hub the brief also asks for; 140 keeps the static glyph clear of the feathered lens edge.
- **Face R 226, satellites R 176 at ±416** (brief: Ø520 tach, Ø330 satellites): the 560 px envelope must hold the visor 23 px clear of the tach ring, and the speed digits need 22 px to the majors.
- **No bloom in this cluster** (see Performance); rank 1–3 elements are lit by their own optics.
- **Hood:** not in the catalog; a forced hood view draws the cockpit table at 0.68 inside the hood envelope.
- **Penpot boards are layout boards** (vector SVG from the zone table); Penpot substitutes a serif for the motorsport faces, which the Penpot file does not have.

## Shared changes requested (for the conductor)
1. **`NeedleDial` two-rate track scale:** a piecewise `DialScale` (shift → limiter magnified, 100 rpm ticks in the wedge). The critique names it as the 992 signature.
2. **`NeedleDial` hollow-hub needle:** a needle option that starts at a root radius with its full base width; lift `porsche_analog/needle.rs` (`Dauphine`) into `common/needle_dial.rs`, and a thinner major tick option (3 px).
3. **Bezel cost:** draw `Bezel::TitaniumRing`'s passes as annulus-bounded quads inside the helper (what `tiled_annulus` does here), and offer a grain-free brushed variant.
4. **`GBall` scale variant** without the crosshair reticle, for analog faces.
5. **Tokens:** bind `lume` (`dayGreen` …) and `arRimTint` into `Tokens` (this cluster derives the lume from `ink` + `go` and has no AR rim), and reconsider the white `classicAnalog.shift` (the critic prefers a coloured strobe, as on the Bosch DDU).
6. **`CarProfile`:** optional shift, peak-torque and peak-power rpm, so the operating band can show from the first frame.
7. **asset-forge registration:** this branch adds one line each to `tools/asset-forge/src/recipes/mod.rs`, `sets/mod.rs` and `main.rs` (`SETS` and the usage text) for `--set porsche_analog`. The shared ledger files (`assets/ASSETS.md`, `assets.json`, `contact-sheet.html`, `forge.lock.json`) carry two appended rows; if they conflict with a sibling branch, take either side and re-run `cargo run --release -p asset-forge -- sheet` after both recipes' outputs are in.

## Known issues / debt
- The sapphire refracts nothing (as in the pilot): no glass layer, the dome reads from fresnel, crescents, the plate and the softbox.
- Live bench host CPU p50 1.02 ms is the pre-existing host cost; the cluster's own CPU is 0.008 ms.
- `Signals::shift_rpm` is a fraction of the limiter; per-gear thresholds are not in the telemetry, so the jewels use one threshold set for every gear.

## What the next Classic Analog chats must know
- Copy: the zone table + `Geom`, `Faces` from `setup.fonts.find`, `at_level()` for on-screen luminance ranks (opaque colours over black), `dimmed_ink()` to tone a shared helper by giving it a palette, `tiled_annulus()` for ring-shaped draws, clip rects around wedges, the asset loader closure with procedural fallbacks.
- Analog faces read best with no bloom pass: give lit elements their own optics and analytic glows.
- `NeedleDial::draw_face` with an adjusted palette gives you the numeral / tick levels without touching shared code.
- Penpot: create your page, `openPage` and check `currentPage.name` in the same `execute_code` call, then import the board as one SVG built from your zone table (`penpot.createShapeFromSvg`); `export_shape` the group to compare.
