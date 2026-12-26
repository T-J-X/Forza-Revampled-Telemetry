# Gt3RsApogee assets

Built by `cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee` (recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. Target: the 2023 992.1 GT3 RS cluster (board v8.3).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `tach_0.png` | rev counter: machined bezel, matte tick track, turned numeral ring, chrome inner ring, black face with the raised GT3 RS script; key at -135° (sRGB, straight alpha) | 552x552 | 147 KB | blender:hero (gt3_rs_apogee::tach, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach/beauty_0.png` |
| `tach_1.png` | rev counter: machined bezel, matte tick track, turned numeral ring, chrome inner ring, black face with the raised GT3 RS script; key at -160° (sRGB, straight alpha) | 552x552 | 147 KB | blender:hero (gt3_rs_apogee::tach, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach/beauty_1.png` |
| `tach_2.png` | rev counter: machined bezel, matte tick track, turned numeral ring, chrome inner ring, black face with the raised GT3 RS script; key at -110° (sRGB, straight alpha) | 552x552 | 148 KB | blender:hero (gt3_rs_apogee::tach, Cycles 256 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `tach/beauty_2.png` |
| `needle_0.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at -135° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_0.png` |
| `needle_1.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at -90° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_1.png` |
| `needle_2.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at -45° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_2.png` |
| `needle_3.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at 0° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_3.png` |
| `needle_4.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at 45° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_4.png` |
| `needle_5.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at 90° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_5.png` |
| `needle_6.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at 135° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_6.png` |
| `needle_7.png` | needle, white lacquer (tinted by the cluster), pointing up from the pivot; frame x -14..14, y -248..52 round the pivot; key at 180° (sRGB, straight alpha) | 28x300 | 2 KB | blender:hero (gt3_rs_apogee::needle, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `needle/beauty_7.png` |
| `hub_0.png` | polished silver domed hub cap; 64 px square; key at -135° (sRGB, straight alpha) | 64x64 | 4 KB | blender:hero (gt3_rs_apogee::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_0.png` |
| `hub_1.png` | polished silver domed hub cap; 64 px square; key at -160° (sRGB, straight alpha) | 64x64 | 4 KB | blender:hero (gt3_rs_apogee::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_1.png` |
| `hub_2.png` | polished silver domed hub cap; 64 px square; key at -110° (sRGB, straight alpha) | 64x64 | 4 KB | blender:hero (gt3_rs_apogee::hub, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `hub/beauty_2.png` |
| `screen_0.png` | side screen cover glass and satin black frame (the cluster angles it to the driver); key at -135° (sRGB, straight alpha) | 431x456 | 92 KB | blender:hero (gt3_rs_apogee::screen, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `screen/beauty_0.png` |
| `screen_1.png` | side screen cover glass and satin black frame (the cluster angles it to the driver); key at -160° (sRGB, straight alpha) | 431x456 | 94 KB | blender:hero (gt3_rs_apogee::screen, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `screen/beauty_1.png` |
| `screen_2.png` | side screen cover glass and satin black frame (the cluster angles it to the driver); key at -110° (sRGB, straight alpha) | 431x456 | 90 KB | blender:hero (gt3_rs_apogee::screen, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `screen/beauty_2.png` |
| `pillar_0.png` | the dark moulded pillar behind the rev counter; key at -135° (sRGB, straight alpha) | 560x468 | 16 KB | blender:hero (gt3_rs_apogee::pillar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pillar/beauty_0.png` |
| `pillar_1.png` | the dark moulded pillar behind the rev counter; key at -160° (sRGB, straight alpha) | 560x468 | 18 KB | blender:hero (gt3_rs_apogee::pillar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pillar/beauty_1.png` |
| `pillar_2.png` | the dark moulded pillar behind the rev counter; key at -110° (sRGB, straight alpha) | 560x468 | 15 KB | blender:hero (gt3_rs_apogee::pillar, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; hero rig) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light (a needle also with its angle). Master `pillar/beauty_2.png` |

## 4K masters (`D:\FH6\dashes\gt3_rs_apogee\masters\`)

Copied by `--masters gt3_rs_apogee`, one sub-folder per job, with a `*_preview.png` beside each.

| Master | What it is |
|---|---|
| `beauty_0.png` | tach, key -135° |
| `beauty_1.png` | tach, key -160° |
| `beauty_2.png` | tach, key -110° |
| `normal.png` | tach, tangent-space normal (16-bit) |
| `height.png` | tach, height (16-bit) |
| `ao.png` | tach, ambient occlusion (16-bit) |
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
| `beauty_0.png` | hub, key -135° |
| `beauty_1.png` | hub, key -160° |
| `beauty_2.png` | hub, key -110° |
| `normal.png` | hub, tangent-space normal (16-bit) |
| `height.png` | hub, height (16-bit) |
| `beauty_0.png` | screen, key -135° |
| `beauty_1.png` | screen, key -160° |
| `beauty_2.png` | screen, key -110° |
| `normal.png` | screen, tangent-space normal (16-bit) |
| `height.png` | screen, height (16-bit) |
| `beauty_0.png` | pillar, key -135° |
| `beauty_1.png` | pillar, key -160° |
| `beauty_2.png` | pillar, key -110° |
| `normal.png` | pillar, tangent-space normal (16-bit) |
| `height.png` | pillar, height (16-bit) |

31 preview(s) written.
