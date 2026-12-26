# RattrapanteSector plate recipe (from board v3)

Text only: nothing here has been rendered. Order (AGENTS.md rule 14): ComfyUI first for the organic textures, then the final 3D in Blender through `tools/asset-forge` hero parts, on the PC's RTX 3070 Ti through `gpu-lock` (local lane only, one job at a time; never `--lane cloud`). Masters go to `D:\FH6\dashes\rattrapante_sector\masters\` (at least 2x the on-screen size, A8); git keeps the compressed runtime PNGs in `assets/clusters/rattrapante_sector/`. The recipe body replaces the empty `tools/asset-forge/src/recipes/rattrapante_sector.rs` (pattern: `recipes/t50_floodlit.rs`, `recipes/koenigsegg_gyro.rs`).

## 0. Geometry the plate must hit (from board v3, px at 4K)

| Item | Cockpit (anchor 1920,1835) | Hood (anchor 1920,1760) |
|---|---|---|
| Hidden pivot below anchor | 640 | 644 |
| Fan | ±55 degrees | ±55 degrees |
| Titanium rail (annulus) | r 856–878, 22 px wide | r 824–844, 20 px |
| Chapter track (enamel flange) | r 826–852 | r 796–820 |
| Applied batons | r 790–822, 14 px wide | r 762–792, 12 px |
| Numerals (printed, Jost) | r 770, 36 px | r 742, 31 px |
| Sapphire gear lens (flat annular sector) | r 500–740, ±13 degrees | r 516–712, ±13 degrees |
| Mechanism band | split-seconds wheel R 480 (teeth 468), column wheel at (−300,204) r 34, levers, ruby chaton | none (dropped for the hood envelope) |
| Envelope | 1200,1515 1440x560 | 1040,1540 1760x400 |

Plate scale: 1 Blender unit = 1 px at 4K; masters rendered at 2x (cockpit plate 2880x1120, hood 3520x800), then downsampled with a Lanczos downsample to 1x for runtime.

## 1. ComfyUI (SDXL base + refiner, 4x upscale to 4096, seamless)

Through `asset-forge` (`hero::sdxl::Job`, `hero::texture::make_texture`), seeds recorded in the ledger. 8 GB VRAM: one job at a time, refiner offloaded.

| Texture | Use | Prompt words (raw material, no object nouns) | Negative | Seeds |
|---|---|---|---|---|
| `enamel_track_black` | chapter-track flange (rehaut) | "black grand feu vitreous enamel, fired glass surface, microscopic bubbles, faint orange-peel, deep gloss, macro, flat lit" (start from the existing `enamel_grand_feu` recipe, restyled black, denoise 0.45) | text, numbers, logo, watch, dial, hands, scratches, dust, colour cast | 4101, 4102, 4103 (pick one, others logged) |
| `enamel_track_red` | printed red sector 0 to +20 degrees | same base, "oxblood red enamel, dark, low chroma" | bright red, orange, pink, text | 4111, 4112 |
| `titanium_spun` | rail and wheel face micro-detail (already proven by the prebuild swatch `spun_titanium_arc_rail.png`) | "grade 5 titanium, fine concentric spin marks, satin, bead-blast tooth, macro" | scratches, logo, text, rust | reuse the prebuild seed from `masters\google-drive\prebuild\` |
| `gold_satin_grain` | pink-gold batons and hand facets (roughness map only) | "18k rose gold, satin brushed grain, linear, very fine, macro" | text, gems, colour noise | 4121, 4122 |

Upscale each to 4096 with 4x-UltraSharp (licence kept, non-commercial, TJX 2026-12-09), half-offset seam pass (`hero::texture::half_offset`, `seam_mask`), check at 1:1 for tiling and edge fringes (the `kit-and-prebuild-reuse-gate` 1:1 vetting) before Blender uses them.

## 2. Blender (headless, asset-forge hero parts)

Rig: `Rig::hero(span, key_az)` with the key at azimuth −135 degrees (upper left), one soft key and a strip fill; the three key variants k0, k1, k2 at −135, −122.5 and −110 degrees (0, 0.5 and 1.0 g lateral, the board's 25 degrees per g swing). Camera orthographic, square to the plate, matched to the 4K envelope.

### Static plate (`plate_cockpit_k0..k2.png`, `plate_hood_k0..k2.png`)

1. **Rail:** `Part::lathe("rail", pivot, z0, profile, …)` cut to ±55 degrees with radial end faces; profile `Profile::new().round(856, 0.0, 0, 3.0).round(867, 2.2, 0, 6.0).round(878, 0.0, 0, 3.0)` (a rounded crest, matching the board's dark inner edge, bright crest, falloff). Material `mat::spun(metal::TITANIUM)` with the `titanium_spun` map, roughness 0.28. End cuts `mat::polished(metal::TITANIUM)`, 0.6 px chamfer.
2. **Chapter flange (rehaut):** `Part::lathe("flange", …)` sloped 25 degrees toward the pivot, r 826–852, `mat::enamel([0.006, 0.006, 0.007])` with `enamel_track_black`; the red sector 0 to +20 degrees as a separate lathe slice with `enamel_track_red` (`mat::enamel([0.09, 0.012, 0.014])`). Railway minute track and the 100 rpm ticks printed as `mat::ink` decals at the board's radii (the ticks are rpm-scaled per car at run time; the plate carries the track rails only, the ticks stay vector in the kit).
3. **Applied batons** (each 1,000 rpm of the example car only for the review plate; the runtime draws batons from the car's own scale, so the plate's batons are sprites, see 3): `Part::extrude` of a 14 x 32 px (12 x 30 hood) faceted bar, bevel 1.2 px, two long facets meeting on a 0.8 px ridge, `mat::polished([0.86, 0.60, 0.50] (rose gold: no ROSE_GOLD constant in `mat::metal`; mix GOLD and COPPER))` roughness 0.18 with `gold_satin_grain` on roughness.
4. **12 o'clock double baton:** two batons 9 px (8 hood) wide, 7 px gap (6 hood), each with a recessed 3.6 px inlay channel; the channel is `mat::emissive([0,0,0],0)` (the kit lights it: amber, white-hot, dark).
5. **Limiter stop:** a 2.6 px polished steel pin at +20 degrees, `mat::polished(metal::STEEL)`.
6. **Sapphire lens setting:** `Part::extrude` of the annular sector outline (polyline from the board's `sector()`), 7 px wide rim, 3 px high, `mat::polished(metal::TITANIUM)`; the crystal itself `Part::extrude(…, thick 2.0, bevel 0.8, mat::sapphire())` with no tint and no frost (the gear prints on its underside in the kit, with a 6 px black keyline).
7. **Mechanism band (cockpit only):** split-seconds wheel `Part::ring` R 480 with 120 teeth as `Part::mesh` (teeth 2.4 px, `mat::polished(metal::STEEL)`), face `mat::spun(metal::TITANIUM)` gain as the board (0.42); column wheel `Part::lathe` with 7 castellations, `mat::polished(metal::STEEL)` plus a blued screw head (`mat::anodised([0.10, 0.16, 0.36])` roughness 0.25, slot cut); clamp levers as `Part::extrude` of the board's angular polylines (17 px bar, 1.5 px chamfer, `mat::polished(metal::STEEL)`), the jaw pads separate so the sprite pair can open and close; ruby `Part::jewel(…, r 7, mat::jewel([0.55, 0.02, 0.06], 0.0, …))` in a `Part::ring` chaton `mat::polished([0.86, 0.60, 0.50] (rose gold: no ROSE_GOLD constant in `mat::metal`; mix GOLD and COPPER))` with three blued screws.

Static plate excludes everything live (hands, gear, speed, lit track, coach band, inlays, shot group): those are kit draws or sprites.

### Sprites (pivot-centred square ortho frames, as `t50_floodlit.rs::sprites()`)

- **Main hand** `needle_k0..k2`: `geom::blade(base, tip 842 (812 hood), half_w 10.0, widest 0.9, ridge 1.5, lume_w 6.4)` (shaft half width 4.5 to 0.66 of the tip is the board; blade() widens linearly, so the board's shaft-then-lance outline may need a `Part::mesh` of its own), `mat::polished([0.86, 0.60, 0.50] (rose gold: no ROSE_GOLD constant in `mat::metal`; mix GOLD and COPPER))` roughness 0.16, lume insert `mat::lume([0.92, 0.89, 0.80], 0.0)` (the kit tints it amber on shift and limiter). Rendered upright; the kit turns it. The cast shadow is the kit's (offset 9 px away from the key).
- **Split hand** `split_k0..k2`: 2.2 px blued steel line, `mat::anodised([0.10, 0.16, 0.36])` roughness 0.22, tip to r 844 (814 hood).
- **Baton** `baton_k0..k2`: one 14 x 32 px (12 x 30 hood) baton per key, upright; the kit places one per 1,000 rpm of the car's scale.
- **Jaw pair** `jaws_open`, `jaws_closed` (cockpit): the two lever tips with pads, gap 9 px open, 0 closed.
- **Column wheel** `column_k0..k2`: the wheel alone, so the kit steps it by 1/7 turn per event.
- **Gear-lens rim** `lens_rim_k0..k2`: the setting alone (the kit lights it amber at shift; that stroke stays vector over it).

Masters at 2x (sprites 2x their on-screen box), runtime at 1x.

## 3. Highlight cap and checks

- After each render: `img::cap_highlights(&mut im, 0.1, 0.195)` on the static plate and the static sprites (batons, jaws, column wheel, lens rim); static peak ≤ 0.35, glint p95 ≤ 0.20. The board's rail allowed a crest to 0.24 under the same knee; keep the crest under 0.24 after the cap.
- Hands are live (they move every frame), so their highlights may run above the static cap, but the lume stays ≤ 0.88.
- Per key: `visual-review static` over k0–k2 and the 7 board states (plate composited with the kit's live layers), structure p95 ≤ 0.20; `stretch` 0 px outside the envelope + 40; `glance` gear ≥ 7:1, speed ≥ 4.5:1, lit track ≥ 3:1; 1:1 tiles of rail, batons, lens and mechanism against the board crops.
- Ledger: each texture and render in `assets/clusters/rattrapante_sector/ASSETS.md` with recipe, seed, licence (the ledgers in `assets/ASSETS.md` are the coordinator's to regenerate).
- Asset check: row in `D:\FH6\orchestrators\asset-check\INBOX.md` with the exact paths before the dash code uses the plate.
