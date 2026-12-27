# SkylineR34Mfd assets

Built by `cargo run --release -p asset-forge -- --lane cloud --masters skyline_r34_mfd build --set skyline_r34_mfd` (recipe `tools/asset-forge/src/recipes/skyline_r34_mfd.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.

Not used from the library: `prebuild/sprites/tach_ring_440_*` (same ring materials, but 440 px; the board's dial is 480 px, so the ring is rendered with the face).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into the sprites) | seamless texture | 4096x4096 | master | comfyui:skyline_r34_mfd::skyline_r34_mfd_dial_print_v3 (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=120121 prompt="extreme macro photograph of matte black powder coat paint, fine uniform orange peel texture with tiny soft pigment flecks, a completely flat painted surface filling the whole frame, top-down, even soft diffuse light, seamless tileable texture, physically based material scan" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour and relief of the tach and mini speedometer faces (one repeat per 512 px). Masters `skyline_r34_mfd_dial_print_v3.png`, `skyline_r34_mfd_dial_print_neutral_e14df4c3f9e5.png` |
| (no runtime file: rendered into the sprites) | seamless texture | 4096x4096 | master | comfyui:skyline_r34_mfd::skyline_r34_mfd_pod_plastic_v3 (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=120122 prompt="extreme macro photograph of dark charcoal textured paint on moulded plastic, fine uniform sandblasted matte finish with tiny soft speckles, a completely flat surface filling the whole frame, top-down, even soft diffuse light, seamless tileable texture, physically based material scan" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the moulded surface of the MFD pods and window frames (one repeat per 384 px). Masters `skyline_r34_mfd_pod_plastic_v3.png`, `skyline_r34_mfd_pod_plastic_neutral_dc36d2fabe33.png` |
| `tach_face_0.png` | tach face (R 226): grained print rendered light grey, tinted to the face colour by the cluster; sprite 460 px round the pivot; key at -135° (sRGB, straight alpha) | 460x460 | 191 KB | blender:hero (skyline_r34_mfd::tach_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_face/beauty_0.png` |
| `tach_face_1.png` | tach face (R 226): grained print rendered light grey, tinted to the face colour by the cluster; sprite 460 px round the pivot; key at -160° (sRGB, straight alpha) | 460x460 | 191 KB | blender:hero (skyline_r34_mfd::tach_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_face/beauty_1.png` |
| `tach_face_2.png` | tach face (R 226): grained print rendered light grey, tinted to the face colour by the cluster; sprite 460 px round the pivot; key at -110° (sRGB, straight alpha) | 460x460 | 182 KB | blender:hero (skyline_r34_mfd::tach_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_face/beauty_2.png` |
| `tach_bezel_0.png` | tach ring (R 226 to 240): matte black plastic with a polished inner chamfer, and the gear window's moulded frame in the oil-pressure slot; sprite 496 px round the pivot, empty inside; key at -135° (sRGB, straight alpha) | 496x496 | 52 KB | blender:hero (skyline_r34_mfd::tach_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_bezel/beauty_0.png` |
| `tach_bezel_1.png` | tach ring (R 226 to 240): matte black plastic with a polished inner chamfer, and the gear window's moulded frame in the oil-pressure slot; sprite 496 px round the pivot, empty inside; key at -160° (sRGB, straight alpha) | 496x496 | 53 KB | blender:hero (skyline_r34_mfd::tach_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_bezel/beauty_1.png` |
| `tach_bezel_2.png` | tach ring (R 226 to 240): matte black plastic with a polished inner chamfer, and the gear window's moulded frame in the oil-pressure slot; sprite 496 px round the pivot, empty inside; key at -110° (sRGB, straight alpha) | 496x496 | 53 KB | blender:hero (skyline_r34_mfd::tach_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach_bezel/beauty_2.png` |
| `hub_0.png` | tach hub cap (R 28): satin black chrome dome over the needle's root; key at -135° (sRGB, straight alpha) | 68x68 | 4 KB | blender:hero (skyline_r34_mfd::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_0.png` |
| `hub_1.png` | tach hub cap (R 28): satin black chrome dome over the needle's root; key at -160° (sRGB, straight alpha) | 68x68 | 4 KB | blender:hero (skyline_r34_mfd::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_1.png` |
| `hub_2.png` | tach hub cap (R 28): satin black chrome dome over the needle's root; key at -110° (sRGB, straight alpha) | 68x68 | 4 KB | blender:hero (skyline_r34_mfd::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_2.png` |
| `needle_0.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at -135° (sRGB, straight alpha) | 24x262 | 1 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_0.png` |
| `needle_1.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at -90° (sRGB, straight alpha) | 24x262 | 2 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_1.png` |
| `needle_2.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at -45° (sRGB, straight alpha) | 24x262 | 2 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_2.png` |
| `needle_3.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at 0° (sRGB, straight alpha) | 24x262 | 1 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_3.png` |
| `needle_4.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at 45° (sRGB, straight alpha) | 24x262 | 1 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_4.png` |
| `needle_5.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at 90° (sRGB, straight alpha) | 24x262 | 2 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_5.png` |
| `needle_6.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at 135° (sRGB, straight alpha) | 24x262 | 2 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_6.png` |
| `needle_7.png` | tach needle, white painted acrylic (tinted by the cluster), pointing up from the pivot; frame x -12..12, y -210..52 round the pivot; key at 180° (sRGB, straight alpha) | 24x262 | 1 KB | blender:hero (skyline_r34_mfd::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_7.png` |
| `pod_tile_0.png` | MFD tile pod 440x250: moulded charcoal housing, a deep step down to the screen opening 20 px in; key at -135° (sRGB, straight alpha) | 452x262 | 30 KB | blender:hero (skyline_r34_mfd::pod_tile, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_tile/beauty_0.png` |
| `pod_tile_1.png` | MFD tile pod 440x250: moulded charcoal housing, a deep step down to the screen opening 20 px in; key at -160° (sRGB, straight alpha) | 452x262 | 30 KB | blender:hero (skyline_r34_mfd::pod_tile, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_tile/beauty_1.png` |
| `pod_tile_2.png` | MFD tile pod 440x250: moulded charcoal housing, a deep step down to the screen opening 20 px in; key at -110° (sRGB, straight alpha) | 452x262 | 30 KB | blender:hero (skyline_r34_mfd::pod_tile, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_tile/beauty_2.png` |
| `pod_g_0.png` | MFD G pod 180x150: as the tile pod; key at -135° (sRGB, straight alpha) | 192x162 | 14 KB | blender:hero (skyline_r34_mfd::pod_g, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_g/beauty_0.png` |
| `pod_g_1.png` | MFD G pod 180x150: as the tile pod; key at -160° (sRGB, straight alpha) | 192x162 | 14 KB | blender:hero (skyline_r34_mfd::pod_g, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_g/beauty_1.png` |
| `pod_g_2.png` | MFD G pod 180x150: as the tile pod; key at -110° (sRGB, straight alpha) | 192x162 | 14 KB | blender:hero (skyline_r34_mfd::pod_g, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pod_g/beauty_2.png` |
| `speed_frame_0.png` | speed window frame 340x150: moulded frame round the LCD, opening 8 px in; key at -135° (sRGB, straight alpha) | 352x162 | 12 KB | blender:hero (skyline_r34_mfd::speed_frame, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `speed_frame/beauty_0.png` |
| `speed_frame_1.png` | speed window frame 340x150: moulded frame round the LCD, opening 8 px in; key at -160° (sRGB, straight alpha) | 352x162 | 12 KB | blender:hero (skyline_r34_mfd::speed_frame, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `speed_frame/beauty_1.png` |
| `speed_frame_2.png` | speed window frame 340x150: moulded frame round the LCD, opening 8 px in; key at -110° (sRGB, straight alpha) | 352x162 | 11 KB | blender:hero (skyline_r34_mfd::speed_frame, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `speed_frame/beauty_2.png` |
| `mini_face_0.png` | mini speedometer face (R 58): grained print rendered light grey, tinted by the cluster; key at -135° (sRGB, straight alpha) | 124x124 | 15 KB | blender:hero (skyline_r34_mfd::mini_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_face/beauty_0.png` |
| `mini_face_1.png` | mini speedometer face (R 58): grained print rendered light grey, tinted by the cluster; key at -160° (sRGB, straight alpha) | 124x124 | 15 KB | blender:hero (skyline_r34_mfd::mini_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_face/beauty_1.png` |
| `mini_face_2.png` | mini speedometer face (R 58): grained print rendered light grey, tinted by the cluster; key at -110° (sRGB, straight alpha) | 124x124 | 15 KB | blender:hero (skyline_r34_mfd::mini_face, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_face/beauty_2.png` |
| `mini_bezel_0.png` | mini speedometer bezel (R 58 to 66): black plastic with a polished inner chamfer, and its hub cap; empty inside; key at -135° (sRGB, straight alpha) | 144x144 | 10 KB | blender:hero (skyline_r34_mfd::mini_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_bezel/beauty_0.png` |
| `mini_bezel_1.png` | mini speedometer bezel (R 58 to 66): black plastic with a polished inner chamfer, and its hub cap; empty inside; key at -160° (sRGB, straight alpha) | 144x144 | 10 KB | blender:hero (skyline_r34_mfd::mini_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_bezel/beauty_1.png` |
| `mini_bezel_2.png` | mini speedometer bezel (R 58 to 66): black plastic with a polished inner chamfer, and its hub cap; empty inside; key at -110° (sRGB, straight alpha) | 144x144 | 10 KB | blender:hero (skyline_r34_mfd::mini_bezel, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `mini_bezel/beauty_2.png` |
| `lamp_cap_0.png` | shift lamp cap, smoked dome lens (R 14) in a black collar, off; the cluster lights it; key at -135° (sRGB, straight alpha) | 40x40 | 2 KB | blender:hero (skyline_r34_mfd::lamp_cap, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `lamp_cap/beauty_0.png` |
| `lamp_cap_1.png` | shift lamp cap, smoked dome lens (R 14) in a black collar, off; the cluster lights it; key at -160° (sRGB, straight alpha) | 40x40 | 2 KB | blender:hero (skyline_r34_mfd::lamp_cap, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `lamp_cap/beauty_1.png` |
| `lamp_cap_2.png` | shift lamp cap, smoked dome lens (R 14) in a black collar, off; the cluster lights it; key at -110° (sRGB, straight alpha) | 40x40 | 2 KB | blender:hero (skyline_r34_mfd::lamp_cap, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `lamp_cap/beauty_2.png` |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/skyline_r34_mfd/`)

Copied by `--masters skyline_r34_mfd`: the Blender outputs into one sub-folder per job (`hero_skyline_r34_mfd_<stem>`), the ComfyUI masters into `comfyui/`, and a `*_preview.png` beside each.

| Master | What it is |
|---|---|
| `skyline_r34_mfd_dial_print_v3.png` | skyline_r34_mfd_dial_print_v3 (ComfyUI, seamless 4096 px) |
| `skyline_r34_mfd_dial_print_neutral_e14df4c3f9e5.png` | skyline_r34_mfd_dial_print_v3 made neutral (luminance only): the file Blender reads |
| `skyline_r34_mfd_pod_plastic_v3.png` | skyline_r34_mfd_pod_plastic_v3 (ComfyUI, seamless 4096 px) |
| `skyline_r34_mfd_pod_plastic_neutral_dc36d2fabe33.png` | skyline_r34_mfd_pod_plastic_v3 made neutral (luminance only): the file Blender reads |
| `beauty_0.png` | tach_face, key -135° |
| `beauty_1.png` | tach_face, key -160° |
| `beauty_2.png` | tach_face, key -110° |
| `normal.png` | tach_face, tangent-space normal (16-bit) |
| `height.png` | tach_face, height (16-bit) |
| `ao.png` | tach_face, ambient occlusion (16-bit) |
| `beauty_0.png` | tach_bezel, key -135° |
| `beauty_1.png` | tach_bezel, key -160° |
| `beauty_2.png` | tach_bezel, key -110° |
| `normal.png` | tach_bezel, tangent-space normal (16-bit) |
| `height.png` | tach_bezel, height (16-bit) |
| `ao.png` | tach_bezel, ambient occlusion (16-bit) |
| `beauty_0.png` | hub, key -135° |
| `beauty_1.png` | hub, key -160° |
| `beauty_2.png` | hub, key -110° |
| `normal.png` | hub, tangent-space normal (16-bit) |
| `height.png` | hub, height (16-bit) |
| `ao.png` | hub, ambient occlusion (16-bit) |
| `beauty_0.png` | needle, key -135° |
| `beauty_1.png` | needle, key -90° |
| `beauty_2.png` | needle, key -45° |
| `beauty_3.png` | needle, key 0° |
| `beauty_4.png` | needle, key 45° |
| `beauty_5.png` | needle, key 90° |
| `beauty_6.png` | needle, key 135° |
| `beauty_7.png` | needle, key 180° |
| `normal.png` | needle, tangent-space normal (16-bit) |
| `height.png` | needle, height (16-bit) |
| `beauty_0.png` | pod_tile, key -135° |
| `beauty_1.png` | pod_tile, key -160° |
| `beauty_2.png` | pod_tile, key -110° |
| `normal.png` | pod_tile, tangent-space normal (16-bit) |
| `height.png` | pod_tile, height (16-bit) |
| `ao.png` | pod_tile, ambient occlusion (16-bit) |
| `beauty_0.png` | pod_g, key -135° |
| `beauty_1.png` | pod_g, key -160° |
| `beauty_2.png` | pod_g, key -110° |
| `normal.png` | pod_g, tangent-space normal (16-bit) |
| `height.png` | pod_g, height (16-bit) |
| `ao.png` | pod_g, ambient occlusion (16-bit) |
| `beauty_0.png` | speed_frame, key -135° |
| `beauty_1.png` | speed_frame, key -160° |
| `beauty_2.png` | speed_frame, key -110° |
| `normal.png` | speed_frame, tangent-space normal (16-bit) |
| `height.png` | speed_frame, height (16-bit) |
| `ao.png` | speed_frame, ambient occlusion (16-bit) |
| `beauty_0.png` | mini_face, key -135° |
| `beauty_1.png` | mini_face, key -160° |
| `beauty_2.png` | mini_face, key -110° |
| `normal.png` | mini_face, tangent-space normal (16-bit) |
| `height.png` | mini_face, height (16-bit) |
| `ao.png` | mini_face, ambient occlusion (16-bit) |
| `beauty_0.png` | mini_bezel, key -135° |
| `beauty_1.png` | mini_bezel, key -160° |
| `beauty_2.png` | mini_bezel, key -110° |
| `normal.png` | mini_bezel, tangent-space normal (16-bit) |
| `height.png` | mini_bezel, height (16-bit) |
| `ao.png` | mini_bezel, ambient occlusion (16-bit) |
| `beauty_0.png` | lamp_cap, key -135° |
| `beauty_1.png` | lamp_cap, key -160° |
| `beauty_2.png` | lamp_cap, key -110° |

65 preview(s) written.
