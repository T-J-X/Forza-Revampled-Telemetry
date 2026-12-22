# Dash blocker: forged-carbon plate

Built by `cargo run --release -p asset-forge -- scrim-plate <masters> <direction map> <out>` (`tools/asset-forge/src/scrim_plate.rs`) from Blender masters made by `asset-forge hero-scrim` (`tools/asset-forge/src/hero/scrim.rs`: Cycles, 256 samples, seed 0, the hero rig at three key positions). Licence: MIT, our own work; the flakes are a procedural texture (seed 93001), no photograph or generated image is in it. Fibre lines: seed 20261222. The overlay draws the plate flat when a file is missing.

| File | What it is | Size | Bytes |
|---|---|---|---|
| `gloss/frame.png` | the plate's machined rim as a 9-slice (for housings; the overlay draws its rim as a line) | 192 x 192 | 32 KB |
| `gloss/body.png` | one repeat of the gloss face under three positions of the key, one per colour channel (red -160°, green -135°, blue -110°); at rest median 0.0035, p95 0.0815, peak 0.346 linear | 2048 x 2048 | 7276 KB |
| `frosted/frame.png` | the plate's machined rim as a 9-slice (for housings; the overlay draws its rim as a line) | 192 x 192 | 29 KB |
| `frosted/body.png` | one repeat of the frosted face under three positions of the key, one per colour channel (red -160°, green -135°, blue -110°); at rest median 0.0047, p95 0.0719, peak 0.319 linear | 2048 x 2048 | 7610 KB |
| `screw.png` | titanium screw (for housings) | 32 x 32 | 0 KB |
| `dzus.png` | Dzus quarter-turn fastener | 32 x 32 | 1 KB |

## Masters

`D:\FH6\orchestrators\scrim\plate\v2\` (body 4096 px, 16-bit, 2 px per runtime px; corner, edge and fasteners at 8 or 16 px per runtime px) and `D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_{layout,direction}.png`.
