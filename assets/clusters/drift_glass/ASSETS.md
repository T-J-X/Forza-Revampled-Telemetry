# DriftGlass assets

Built by `cargo run --release -p asset-forge -- --lane cloud --masters drift_glass build --set drift_glass` (recipe `tools/asset-forge/src/recipes/drift_glass.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `tarmac.png` | seamless asphalt, grey, pressed to mean linear luminance 0.022 (cap 0.07) | 4096x4096 | 6770 KB | comfyui:drift_glass::TARMAC (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=81513 prompt="macro photograph of dark asphalt road surface seen from directly above, fine crushed stone aggregate in black bitumen, faint dark tyre rubber deposits, worn and dusty, flat top-down, filling the whole frame, even soft overcast light, seamless tileable texture, physically based material scan" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the ground under the judge's window, scrolled at the car's speed (22 px per metre). Master `drift_glass_tarmac.png` |
| `bar_0.png` | the shift-light bar: black anodised housing, 15 black-chrome bezels and smoked lens domes; covers x -512..512, y -321..-261; key at -135° (sRGB, straight alpha) | 1024x60 | 31 KB | blender:hero (drift_glass::bar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `bar/beauty_0.png` |
| `bar_1.png` | the shift-light bar: black anodised housing, 15 black-chrome bezels and smoked lens domes; covers x -512..512, y -321..-261; key at -160° (sRGB, straight alpha) | 1024x60 | 36 KB | blender:hero (drift_glass::bar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `bar/beauty_1.png` |
| `bar_2.png` | the shift-light bar: black anodised housing, 15 black-chrome bezels and smoked lens domes; covers x -512..512, y -321..-261; key at -110° (sRGB, straight alpha) | 1024x60 | 35 KB | blender:hero (drift_glass::bar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `bar/beauty_2.png` |
| `frame_0.png` | the judge's window rim: black anodised, 5 px wide, radius 10; covers x -300..300, y 7..237; key at -135° (sRGB, straight alpha) | 600x230 | 12 KB | blender:hero (drift_glass::frame, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `frame/beauty_0.png` |
| `frame_1.png` | the judge's window rim: black anodised, 5 px wide, radius 10; covers x -300..300, y 7..237; key at -160° (sRGB, straight alpha) | 600x230 | 13 KB | blender:hero (drift_glass::frame, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `frame/beauty_1.png` |
| `frame_2.png` | the judge's window rim: black anodised, 5 px wide, radius 10; covers x -300..300, y 7..237; key at -110° (sRGB, straight alpha) | 600x230 | 14 KB | blender:hero (drift_glass::frame, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `frame/beauty_2.png` |
| `glass_0.png` | the window's smoked polycarbonate cover glass, reflections only; covers x -300..300, y 7..237; key at -135° (sRGB, straight alpha) | 600x230 | 29 KB | blender:hero (drift_glass::glass, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `glass/beauty_0.png` |
| `glass_1.png` | the window's smoked polycarbonate cover glass, reflections only; covers x -300..300, y 7..237; key at -160° (sRGB, straight alpha) | 600x230 | 31 KB | blender:hero (drift_glass::glass, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `glass/beauty_1.png` |
| `glass_2.png` | the window's smoked polycarbonate cover glass, reflections only; covers x -300..300, y 7..237; key at -110° (sRGB, straight alpha) | 600x230 | 29 KB | blender:hero (drift_glass::glass, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `glass/beauty_2.png` |
| `car_0.png` | the car seen from above, nose up: graphite metallic coupé, black-glass canopy, four tyres; a 128 px square centred on the car; key at -135° (sRGB, straight alpha) | 128x128 | 6 KB | blender:hero (drift_glass::car, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `car/beauty_0.png` |
| `car_1.png` | the car seen from above, nose up: graphite metallic coupé, black-glass canopy, four tyres; a 128 px square centred on the car; key at -160° (sRGB, straight alpha) | 128x128 | 6 KB | blender:hero (drift_glass::car, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `car/beauty_1.png` |
| `car_2.png` | the car seen from above, nose up: graphite metallic coupé, black-glass canopy, four tyres; a 128 px square centred on the car; key at -110° (sRGB, straight alpha) | 128x128 | 6 KB | blender:hero (drift_glass::car, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig with the sky at 0.4, the world at 0.5 and a top strip, at power 0.55) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `car/beauty_2.png` |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/drift_glass/`)

Copied by `--masters drift_glass`: the Blender outputs into one sub-folder per job (`hero_drift_glass_<stem>`), the ComfyUI master into `comfyui/`, and a `*_preview.png` beside each.

| Master | What it is |
|---|---|
| `drift_glass_tarmac.png` | asphalt with tyre-rubber deposits (ComfyUI, seamless 4096 px) |
| `beauty_0.png` | bar, key -135° |
| `beauty_1.png` | bar, key -160° |
| `beauty_2.png` | bar, key -110° |
| `beauty_0.png` | frame, key -135° |
| `beauty_1.png` | frame, key -160° |
| `beauty_2.png` | frame, key -110° |
| `beauty_0.png` | glass, key -135° |
| `beauty_1.png` | glass, key -160° |
| `beauty_2.png` | glass, key -110° |
| `beauty_0.png` | car, key -135° |
| `beauty_1.png` | car, key -160° |
| `beauty_2.png` | car, key -110° |

13 preview(s) written.
