# KineticLiquidMetal assets

Built by `cargo run --release -p asset-forge -- --masters kinetic_liquid_metal build --set kinetic_liquid_metal` (recipe `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural track when the file is missing. It also reads two files of the shared pre-built kit, `prebuild/computed/liquid_metal_studio_env.png` (what the metal mirrors) and `prebuild/computed/oil_on_mercury_film.png` (the oil film's colour), listed in `prebuild/manifest.json`.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `studio_env.png` | environment, octahedral (z at the viewer in the centre, the kit's `oct_uv`); sRGB 8-bit; white = radiance 16 | 2048x2048 | 211 KB | computed: kinetic_liquid_metal::front_fill_env = prebuild::liquid::studio plus a front fill: a soft disc 56° across centred 8° above the viewer, radiance 0.9 (brighter at its top), 2x2 supersampled | MIT (asset-forge) | what the drop and the thread mirror: the shared studio's lights at the rim, the front fill on the flat top. Master `studio_env_master.png` (16-bit linear, 4096²) |
| `track.png` | machined 240° track (black anodised top, lathe-turned, bevelled edges) and the boss collar (diamond-cut chamfer, black land), seen from the front (sRGB, straight alpha) | 504x504 | 61 KB | blender:hero (kinetic_liquid_metal::track_scene, track r 232 w 28 from 150° over 240°, collar r 84..100, Cycles 384 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at its rest key) | MIT (asset-forge) | the track under the tach thread and the collar round the glass boss, drawn centred on the drop's centre and dimmed to the static-luminance cap. Master `track/beauty_0.png` |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/kinetic_liquid_metal/`)

Copied by `--masters kinetic_liquid_metal`: the Blender outputs into `hero_kinetic_liquid_metal_track/` and a `*_preview.png` beside each for the tracker.

| Master | What it is |
|---|---|
| `studio_env_master.png` | studio with the front fill, 16-bit linear octahedral |
| `beauty_0.png` | track and collar, rest key |
| `normal.png` | track and collar, tangent-space normal (16-bit) |
| `height.png` | track and collar, height (16-bit) |
| `ao.png` | track and collar, ambient occlusion (16-bit) |

5 preview(s) written.
