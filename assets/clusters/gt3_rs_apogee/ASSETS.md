# Gt3RsApogee assets

Built by `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee` (recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into the pod sprite) | seamless dial texture, shared with PorscheAnalog | 4096x4096 | master | comfyui:porsche_analog::DIAL_GRAIN (SDXL base 1.0 + refiner when installed, 1024Â², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=70701 prompt="extreme macro photograph of matte black powder coat paint, fine uniform orange peel texture with tiny soft pigment flecks, a completely flat painted surface filling the whole frame, top-down, even soft diffuse light, seamless tileable texture, physically based material scan" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour and relief of the dial face in the pod scene (one repeat per 768 px). Master `porsche_analog_dial_grain_neutral_580672d04e70.png` |
| `pod_0.png` | main dial pod: O500 grained matte near-black dial, machined titanium ring R 250 to 262 with a diamond-cut inner chamfer, six gold iridite fasteners; 540 px square, centred on (1920, 1812); key at -135Â° (sRGB, straight alpha) | 540x540 | 165 KB | blender:hero (gt3_rs_apogee::pod, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pod/beauty_0.png` |
| `pod_1.png` | main dial pod: O500 grained matte near-black dial, machined titanium ring R 250 to 262 with a diamond-cut inner chamfer, six gold iridite fasteners; 540 px square, centred on (1920, 1812); key at -160Â° (sRGB, straight alpha) | 540x540 | 173 KB | blender:hero (gt3_rs_apogee::pod, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pod/beauty_1.png` |
| `pod_2.png` | main dial pod: O500 grained matte near-black dial, machined titanium ring R 250 to 262 with a diamond-cut inner chamfer, six gold iridite fasteners; 540 px square, centred on (1920, 1812); key at -110Â° (sRGB, straight alpha) | 540x540 | 163 KB | blender:hero (gt3_rs_apogee::pod, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pod/beauty_2.png` |
| `ball_0.png` | attitude ball: matte two-tone sphere R 118 (charcoal over graphite) in a stepped machined cage and roll ring out to R 148 with four cap screws; 312 px square, centred on (1440, 1830); key at -135Â° (sRGB, straight alpha) | 312x312 | 58 KB | blender:hero (gt3_rs_apogee::ball, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `ball/beauty_0.png` |
| `ball_1.png` | attitude ball: matte two-tone sphere R 118 (charcoal over graphite) in a stepped machined cage and roll ring out to R 148 with four cap screws; 312 px square, centred on (1440, 1830); key at -160Â° (sRGB, straight alpha) | 312x312 | 57 KB | blender:hero (gt3_rs_apogee::ball, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `ball/beauty_1.png` |
| `ball_2.png` | attitude ball: matte two-tone sphere R 118 (charcoal over graphite) in a stepped machined cage and roll ring out to R 148 with four cap screws; 312 px square, centred on (1440, 1830); key at -110Â° (sRGB, straight alpha) | 312x312 | 57 KB | blender:hero (gt3_rs_apogee::ball, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig at cabin power) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `ball/beauty_2.png` |
| `ball_albedo.png` | attitude ball equirectangular albedo (sRGB): upper half sky #76787C, lower half #050506, meridians and parallels every 30 degrees, ticks every 10 degrees and numerals in tens on the horizon (Saira 600), red pole caps of 14 degrees | 4096x2048 | 24 KB | svg:gt3_rs_apogee_ball::albedo_svg (resvg, no randomness) | MIT (asset-forge); Saira is OFL | wrapped on `ball.glb`; every static pixel at or under 0.20 relative luminance (the kit lights it, never adds to it) |
| `ball.glb` | attitude ball: unit UV sphere, Y up, poles on Y, longitude 0 on +Z; 2000 triangles; POSITION, NORMAL, TEXCOORD_0 (equirectangular, v = 0 at the north pole) | 1107 vertices | 48 KB | rust:gt3_rs_apogee_ball::ball_glb (40 x 26) | MIT (asset-forge) | the kit's mesh pass scales it to the ball's radius; the albedo is `ball_albedo.png` (the mesh pass does not read UVs yet, see RESEARCH.md KPR5) |
| `gold_matcap_512.png` | gold matcap, linear light RGBA, a unit disk (alpha 0 outside): gold's conductor Fresnel (n 0.143, 0.375, 1.442; k 3.983, 2.386, 1.603 at red, green and blue) lit by a sky, a key box upper right and a rim box left | 512x512 | 53 KB | rust:gt3_rs_apogee_ball::gold_matcap (no randomness) | MIT (asset-forge) | the foil backing, the ring accents and the craft; the kit multiplies it by the palette's gold weight |
| `gold_fresnel_lut.png` | gold Fresnel table from gold's optical constants, 256 samples over cos θ (index 0 is grazing; linear, 16-bit) | 256x1 | 1 KB | prebuild kit `gold_fresnel_lut_master.png` | MIT (asset-forge) | the gold's angle response |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/gt3_rs_apogee/`, and the work drive, `D:\FH6\dashes\gt3_rs_apogee\masters\`)

Copied by `--masters gt3_rs_apogee`: the Blender outputs into one sub-folder per job (`hero_gt3_rs_apogee_<stem>` on Drive, `<stem>` on the work drive), the ComfyUI master into `comfyui/` (Drive) or `textures/` (work drive), and a `*_preview.png` beside each for the tracker.

| Master | What it is |
|---|---|
| `porsche_analog_dial_grain.png` | dial grain (ComfyUI, seamless 4096 px) |
| `porsche_analog_dial_grain_neutral_580672d04e70.png` | dial grain made neutral (luminance only, mid-grey mean, fixed spread): the file Blender reads |
| `beauty_0.png` | pod, key -135Â° |
| `beauty_1.png` | pod, key -160Â° |
| `beauty_2.png` | pod, key -110Â° |
| `normal.png` | pod, tangent-space normal (16-bit) |
| `height.png` | pod, height (16-bit) |
| `ao.png` | pod, ambient occlusion (16-bit) |
| `beauty_0.png` | ball, key -135Â° |
| `beauty_1.png` | ball, key -160Â° |
| `beauty_2.png` | ball, key -110Â° |
| `normal.png` | ball, tangent-space normal (16-bit) |
| `height.png` | ball, height (16-bit) |
| `ao.png` | ball, ambient occlusion (16-bit) |
| `gt3_ball_albedo_4096x2048.png` | ball albedo, equirectangular 4096x2048 |

15 preview(s) written.
