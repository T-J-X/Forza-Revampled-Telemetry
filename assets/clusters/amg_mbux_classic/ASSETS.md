# AmgMbuxClassic assets

Built by `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic` (recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs` with its two modules, hero library `tools/asset-forge/src/hero/`), plates v5 for board v4.0 (`D:\FH6\dashes\amg_mbux_classic\boards\v4_0\`). Every file is a still part of the picture: the hairlines, ticks, numerals, needles, red zone, limiter block, small gauges, page figures and every other readout are the cluster's live vectors, and no figure or letter is in a file. Every file was measured after box-filtering (linear luminance over the pixels with alpha of a half or more), and the build refuses to write one over its limit or with a long face of one even tone (`hero::gate`); highlights roll off under the peak (`img::cap_highlights`), and every file is dithered by up to half an 8-bit step before it is quantised. The cluster draws a fallback for a file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: it is in both plates) | landscape: still sand dunes in the last blue light, no cloud, no road | 6144x2400 | master | comfyui:amg_mbux_classic::landscape (SDXL base 1.0, dpmpp_2m karras 30 steps cfg 6, 1536x600, painted at denoise 0.72 over the recipe's own sketch, 4x-UltraSharp) seed=6101 prompt="wide panoramic photograph of smooth sand dunes at deep blue hour long after sunset, long sweeping dune ridges with crisp wind carved crests, clear empty cloudless sky, smooth gradient from deep navy blue overhead to a pale steel blue glow low along the horizon, cool blue light grazing the dune faces, fine wind ripples in the sand, dark shadowed foreground, minimal, serene, very wide angle, long exposure, ultra detailed, sharp focus", then placed (horizon at 187 of 560 px), faded to black above and below, and set to luminance 0.082 at its 0.995 quantile | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp CC BY-NC-SA 4.0; MIT (asset-forge) | the scene behind both dials and the page. Masters `comfyui/landscape.png`, `comfyui/landscape_graded.png`, and `comfyui/ground_master.png` with the dials' faces |
| `plate.png` | the still picture of the display over the cockpit envelope (sRGB, straight alpha) | 1440x560 | 638 KB | blender:hero (amg_mbux_classic::scene, Cycles 384 samples, ortho at 2 px per 4K px, the film's light and five windows) seed=0 (Cycles seed fixed, not animated), laid together with the pictures behind the glass by asset-forge:amg_mbux_classic::plate and box-filtered to 1:1; the metal's highlights roll off from 0.05 towards 0.235, so the frame's lit metal on its own is at p95 0.185 (limit 0.195); luminance p95 0.084 (limit 0.2), peak 0.246 (under 0.35; highlights roll off from 0.235 towards 0.34) | MIT (asset-forge), the landscape as above | the ground of the whole dash with its housing on, under every live line, figure and needle. Masters `hero_amg_mbux_classic_metal/` and its three neighbours |
| `plate_open.png` | the still picture of the display over the cockpit envelope (sRGB, straight alpha) | 1440x560 | 423 KB | blender:hero (amg_mbux_classic::scene, Cycles 384 samples, ortho at 2 px per 4K px, the film's light and five windows) seed=0 (Cycles seed fixed, not animated), laid together with the pictures behind the glass by asset-forge:amg_mbux_classic::plate and box-filtered to 1:1; the metal's highlights roll off from 0.05 towards 0.235, so the frame's lit metal on its own is at p95 0.185 (limit 0.195); luminance p95 0.041 (limit 0.2), peak 0.245 (under 0.35; highlights roll off from 0.235 towards 0.34) | MIT (asset-forge), the landscape as above | the same with the housing switched off in the OSD: the dials keep their rims and the page is open. Masters `hero_amg_mbux_classic_metal/` and its three neighbours |
| `needle.png` | a part that turns, for a needle that points up (sRGB, straight alpha, 2 texels per 4K px) | 32x272 | 3 KB | blender:hero (amg_mbux_classic::scene, Cycles 384 samples, ortho at 8 px per 4K px) seed=0 (Cycles seed fixed, not animated), box-filtered | MIT (asset-forge) | a needle of glowing acrylic, lit alike from all sides because it turns; it fades out towards the pivot. Its colour, its white core and its shadow are drawn live. Master `hero_amg_mbux_classic_needle/` |
| `glow.png` | a part that turns, for a needle that points up (sRGB, straight alpha, 2 texels per 4K px) | 440x352 | 86 KB | blender:hero (amg_mbux_classic::scene, Cycles 384 samples, ortho at 4 px per 4K px) seed=0 (Cycles seed fixed, not animated), box-filtered | MIT (asset-forge) | the light the needle throws on the face, the well's wall and the lip over its tip, in white; added to the plate in the needle's colour and turned with it. Master `hero_amg_mbux_classic_glow/` |

## Masters (`D:\FH6\dashes\amg_mbux_classic\masters\` on the FH6 drive, else Google Drive `FH6 WheelDash v2 - 4K Masters/amg_mbux_classic/`)

Copied by `--masters amg_mbux_classic`: the landscape and the composed pictures into `comfyui/`, the Blender renders into `hero_amg_mbux_classic_*/`, and a `*_preview.png` beside each for the tracker.

| Master | What it is |
|---|---|
| `landscape.png` | the landscape as ComfyUI enlarged it |
| `landscape_graded.png` | the landscape placed, faded and graded (16-bit, 2 px per 4K px) |
| `ground_master.png` | the pictures behind the glass: both dial faces and the page (16-bit, 2 px per 4K px) |
| `beauty_0.png` | the metal, the wells and the satin faces as Cycles rendered them |
| `beauty_0.png` | what the cover glass mirrors |
| `beauty_0.png` | the metal's shadow on the page |
| `beauty_0.png` | the metal's shadow in the wells |
| `beauty_0.png` | the needle, pointing up |
| `beauty_0.png` | the light the needle throws on its dial |

9 preview(s) written.
