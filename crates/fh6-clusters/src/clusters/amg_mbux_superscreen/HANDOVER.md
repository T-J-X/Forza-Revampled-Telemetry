# HANDOVER: Cluster · AMG MBUX Superscreen (catalog row 4, build #9, Modern Digital 2027, cockpit)

**Chat / branch:** AmgMbuxSuperscreen cluster chat, `claude/cluster-amgmbux-7ec24b`  **Date:** 2026-11-23  **Result:** ✅ complete (Penpot page, bespoke Blender + ComfyUI materials, clean critique pass on round 5)

## Exit criteria (`CLUSTER_PROMPT.md`)
| Criterion | Met? | Evidence |
|---|---|---|
| Design board has 4 states per view | ✅ | Penpot page `07 · AmgMbuxSuperscreen` (page ID `b568ed3f-64cd-806f-8008-fdcd814ff664`) in the master file: 4 cockpit boards at 3840 × 2160 with the cockpit and hood envelopes and anchors as guides, drawn from the module's geometry (rev 2, after critique rounds 1–2), plus a motion + materials notes board. Board IDs below. Cockpit only (the catalog lists no hood view; the forced hood draws the same object at 70%). |
| Module complete, no TODOs, goldens pass | ✅ | `mod.rs`; `cargo test -p fh6-clusters amg_mbux_superscreen`: 7 unit tests + the golden test (4 images) pass |
| 4K renders + 60-frame sequence in `mockups/AmgMbuxSuperscreen/` | ✅ | `cargo run --release -p preview-export -- --cluster AmgMbuxSuperscreen` |
| Live demo verified, GPU under 0.5 ms recorded | ✅ | GPU p50 0.273 / p99 0.284 ms (sequence, quiet GPU); live run below |
| Bespoke Blender + ComfyUI assets, visibly used; materials dominate | ✅ | Blender: the whole envelope as one rendered object (×2 lights), the sapphire lens (×2), the glass sheen, the ego arrow glTF. ComfyUI: brushed aluminium and ceramic frit plates inside the hardware render, the light-guide plate in the bar cells and trim light guide. Before/after pair below. |
| Critique passed, with notes | ✅ | 5 rounds (`ui-ux-designer` agent, plus my own `design:design-critique` pass), ending in a clean PASS that answers "physical and rendered" |
| Handover written | ✅ | this file |

## What it is
"Pillar-to-pillar black glass" as one physical object. The cockpit envelope (1440 × 560) is modelled in Blender to the module's layout and rendered in Cycles, top-down and orthographic, once per key-light azimuth (−160°, −110°); lateral G blends the two. The object:
- a black, clear-coated glass pane (1432 × 522, r 28) with a 14 px ceramic frit band printed round it (ComfyUI frit plate);
- under it, a brushed aluminium trim strip (ComfyUI brushed plate) holding a frosted acrylic light guide;
- on the glass: a dark brushed-titanium performance-bar extrusion with 40 matte glass cells, 11 gloss-black diamond LED caps in gunmetal bezels, the gunmetal bezel of the gear lens, the dark titanium rim of the trail window.

A separately rendered sheen (the pane reflecting one soft softbox) slides ±170 px across the upper pane with lateral G. Every live value is light drawn on that hardware:
1. **Rank 1:** the gear (Saira Condensed 700, cap 180) under a polished sapphire dome (Blender, Ø260, front-surface reflection only: one soft key highlight crossing the glyph at 10–11 o'clock and a cool rim kick at 4–5 o'clock), a glow kept inside the lens and an optical fall-off towards the rim; the 11 diamonds lit inside their caps (converging `ShiftLights` fill).
2. **Rank 2:** the speed (Saira 300, cap 112, no bloom), its unit right-aligned under the digit cells.
3. **Rank 3:** the performance bar: the glass cells fill from idle to the car's shift rpm in `primary`, the light extracted dot by dot through the ComfyUI light-guide plate, led by an end cap in the live phase colour.
4. **Rank 4:** the trail window (680 × 84): a phase-painted light curtain of the last 120 trail samples behind the Blender ego arrow, from an orbit camera pitched 55° on the car's right (heading right), about 8 s of travel, a dashed 1.5 s predicted arc ahead. TRAIL, never NAV.
5. The trim strip's light guide glows in the live phase colour (primary on power, ink coasting, red braking), brighter with that pedal: the material carries data.
6. Shy power / torque (derived: power ÷ engine speed) / boost tiles in Titillium Web; the logo zone at the lower right.

Signature moments: the phase-painted contrail (braking points of the last corner stay red in the curtain); the limiter, where only the diamonds strobe (10 Hz, 50% duty, fully unlit off phase, white-hot cores, after a 100 ms hold; a breath in reduced-flash mode) while the bar holds full and the lens rim holds a steady `shift`; the gear change with a light sweep across the lens bezel.

## Renders
- `docs/handover-shots/cluster-amg_mbux_superscreen-02_mid_cruise.png`, `-03_redline_strobe.png`, `-04_drift_braking.png` (full 4K frames)
- **Materials before/after (full frame):** `docs/handover-shots/cluster-amg_mbux_superscreen-assets-before.png` (procedural fallback: vector rims and outlines, `car_proxy` box) and `-assets-after.png` (the Blender object with the ComfyUI materials), same frame of the scripted lap; 1:1 crops `-assets-before-crop.png` / `-assets-after-crop.png`
- **Trail signature on a long drive:** `-trail-hairpin.png` (hairpin entry under braking: the red braking span and the curve) and `-trail-exit.png` (power exit). Rendered by a scratch driver outside the repo (scripted lap through `review::Driver`), because the 4 review states only accumulate 0.5 s of driving.
- `-upshift_frame43.png` (sequence frame 43: the upshift, the bezel sweep, the bar drop)
- Everything else is in `mockups/AmgMbuxSuperscreen/` (gitignored; regenerate with the command above).

## Bespoke assets (`assets/clusters/amg_mbux_superscreen/`, ledger `ASSETS.md` there)
| File | Tool | What | Fallback |
|---|---|---|---|
| `hardware_l160.png`, `hardware_l110.png` | **Blender 5.3**, Cycles 160 spp at 2 px/px, box-downsampled, seed 9101 | the whole physical object (above), one per key light | procedural pane, rims and outlines |
| `sheen.png` | **Blender**, Cycles | the pane's own reflection of one soft-edged softbox (smoothstep falloff), slid with lateral G | none (omitted) |
| `gear_lens_l160.png`, `gear_lens_l110.png` | **Blender**, Cycles 1024 spp | polished sapphire dome (IOR 1.77), front-surface reflection of two soft emitters | procedural crescent + fresnel rim |
| `ego_arrow.glb` | **Blender** glTF | faceted chamfered delta arrowhead, 168 tris, brand-tinted in the kit mesh pass | `MeshData::car_proxy` |
| `lightguide.png` | **ComfyUI** SDXL + 4x-UltraSharp, seed 9102 | laser-etched extraction dots, seamless | flat fill |
| `brushed_alu.png` (build input) | **ComfyUI**, seed 9103 | brushed aluminium; drives roughness + bump of the trim strip, bezels and bar rail inside the render | noise in the recipe |
| `frit.png` (build input) | **ComfyUI**, seed 9104 | ceramic frit dots; drives the frit band's print and roughness inside the render | voronoi in the recipe |

Recipe: `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs` (`cargo run --release -p asset-forge -- build --set amg_mbux_superscreen`; SDXL plates cached by fingerprint, Blender renders re-run, ComfyUI VRAM freed with `/free` before Cycles).

## Critique (`ui-ux-designer` agent, 5 rounds; my `design:design-critique` pass alongside)
| Round | Verdict | "Physical and rendered, or vector UI?" | What changed after it |
|---|---|---|---|
| 1 | FAIL | vector UI: chrome picture frame, stripe sheen, spinner-like lens arcs, cramped stack | frit pane + trim strip with live light guide, gunmetal bezels, soft sheen, roomier layout, quieter tiles, heavier speed |
| 2 | FAIL (close) | physical, except a stroke-like window rim and grey frit | matte cells (a baked highlight was faking rpm), glow kept inside the lens, sliver curtain, darker frit/trim, full-depth strobe |
| 3 | FAIL (narrow) | physical | lens rebuilt as a front-surface dome with soft emitters, luminance caps, interpolated curtain |
| 4 | FAIL (one regression) | physical | curtain slivers culled to the window before the cap (the newest segment lost its body), lens key raised to 63° |
| 5 | **PASS** | **physical and rendered; vectors only for live data** | — |

Accepted design calls: the lavender limiter is the family's `shift` token; the trail is heading-right because the window is 680 × 84 (a flight-recorder side replay); N at 72% ink is the shared HeroGear convention; the lens ring and the bar's end cap hold steady at the limiter (the brief: only the diamonds strobe); no contact shadow (invisible over the OLED-black scrim, 0.05 ms).

## Verification output
```
cargo test -p fh6-clusters amg_mbux_superscreen
test result: ok. 7 passed; 0 failed (unit: envelope, top-to-bottom clearances, bar idle→shift, trail ring + phase, right-turn geometry, climb + bad input, camera)
test amg_mbux_superscreen ... ok   (golden_images, 4 states)

preview-export --cluster AmgMbuxSuperscreen (quiet GPU, final code)
  01_idle 0.266 ms · 02_mid_cruise 0.280 ms · 03_redline_strobe 0.296 ms · 04_drift_braking 0.283 ms
  sequence: 60 frames, GPU p50 0.273 ms, p99 0.284 ms
```
Workspace gates and the live run are appended below.

## My calls
- **Materials over vectors (TJX's 2179a66 bar):** the whole envelope is one Blender object; vectors draw only live data. The before/after pair is full-frame.
- **Geometry vs the brief:** lens Ø260 / gear cap 180 instead of Ø280 / 200, trail window 680 × 84 instead of 640 × 180, so the stack keeps ≥ 18 px gaps inside 560 px with the frit and trim (critique round 1 asked for room).
- **Trail honesty:** dead-reckoned from verified signals only (speed, the velocity vector for slip, lateral acceleration for ω = a_lat / v, the local vertical velocity for elevation). World position, yaw and angular velocity are not in the golden packets. Fixed 120-sample ring + `[u8; 120]` phase ring, no allocation.
- **Torque** is derived (power ÷ engine speed): `fh6-core` does not decode a torque field.
- **No bloom on the gear or speed:** a bezelled lens contains its light (an inside glow instead); speed stays crisp. One bloom layer holds every other emissive core (diamonds, end cap, light-guide line, limiter rim).
- **OLED care:** the whole object orbits ≤ 3 × 2 px over 240 / 170 s; static material is capped near 40% sRGB.
- **Perf:** images fill plain rects (the PNG alpha carries the silhouette) and the sheen fills only the region its softbox lights; together ≈ 0.12 ms saved.

## Known issues / debt
- The asset build rewrites the shared `assets/ASSETS.md`, `assets.json`, `contact-sheet.html`, `forge.lock.json` (asset-forge's generic ledger step); revert them after a build. Request below.
- `FH6_WheelDash --bench-seconds` rewrites the shared `docs/perf/engine.md`; I reverted it.
- Follow-ups beyond this cluster (critique round 5's "beat the Hyperscreen" list): live cockpit refraction through the lens (WGC capture path), light-guide pulses that flow with the pedal, per-layer g-force parallax.

## Requests for shared code (not changed here)
- **asset-forge:** a `--no-ledger` flag (or skip the shared ledger for sets that keep their own `ASSETS.md`); a `Comfy::free()` method (my recipe posts `/free` itself).
- **kit:** document that a full-envelope `ImagePaint` on `round_rect` costs ≈ 0.04 ms more than on `rect` at 4K.

## What the next phases must know
- Penpot: page `07 · AmgMbuxSuperscreen` `b568ed3f-64cd-806f-8008-fdcd814ff664`; boards `01_idle` `b568ed3f-64cd-806f-8008-fdcdaf3b2434`, `02_mid_cruise` `b568ed3f-64cd-806f-8008-fdcdb2456a55`, `03_redline_strobe` `b568ed3f-64cd-806f-8008-fdcdb6998081`, `04_drift_braking` `b568ed3f-64cd-806f-8008-fdcdbe2e3092`, notes `b568ed3f-64cd-806f-8008-fdcdc54671e6`. `penpot.openPage` is asynchronous: poll `currentPage.name`; text sizes are valid only after a tick.
- The physical layout constants live twice: `mod.rs` (`PANE`, `STRIP`, `GUIDE`, `BAR`, `DIAMOND_*`, `LENS_*`, `WINDOW`) and the recipe (`PANE`, `STRIP`, `GUIDE`, `BAR`, `CELLS`, `DIAMONDS`, `LENS`, `TRAIL`). Change both and rebuild the assets.
- Modern Digital siblings can reuse the recipe's patterns: one full-envelope hardware render per light, soft-edged mesh emitters for clean dome reflections, and a separately rendered sheen.
