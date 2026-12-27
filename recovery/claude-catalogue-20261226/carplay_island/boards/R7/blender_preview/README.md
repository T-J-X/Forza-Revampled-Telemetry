# CarplayIsland R7: Blender preview (TJX asked 2026-12-15: "yes", "approve")

What: the five R7 board states with the island, centre card and both dial lenses as real glass, rendered in Cycles. This is a look preview before the build chat. It is not a runtime asset, and the kit draws the glass with `OpticalGlass` at run time.
- Light layer: each board's own `_preview.html` minus its drawn rims (`*_light.png`, 2880x1120 via headless Chrome at 2x), used as a pure emitter at z = 0.
- Glass: the board's rim outlines (`*_glass.svg`) extruded into slabs with rounded edges, 1 board px = 1 mm. Synthetic sapphire is n 1.768, roughness 0, no tint. The island is 12 mm thick (edge radius 5.5 mm), the card 14 mm (6 mm), the dials 10 mm (4.5 mm), and all sit 1.5 mm above the light.
- Light: the dash's own baked studio (`masters\studio_{px,nx,py,ny,pz,nz}.exr`, 94° faces), resampled to a 2048x1024 equirect. One key strip at 53° up, plus the horizon ring and the desaturated cabin plate.
- Camera: orthographic on the view axis, the kit's viewer. 256 samples, denoised, Standard view.
- Script: `r7_glass.py` (Blender 5.3, `blender -b --factory-startup --python r7_glass.py -- <dir> <samples> <scale> <states...>`, env var `R7_ENV_GAIN`), `prep2.mjs` splits the boards.

Read:
- **Cabin lines:** there are no curved cabin lines in any rim at 1:1, so first-render check (a) has a Blender-side yes.
- **Rim refraction:** the rims bend what is under them by about 1.46 b (optics.md §4). Ticks right under the dial rims shift and shorten, and nothing else moves.
- **Rim brightness:** the studio at ×1 gives hairline rims about as bright as the board's drawn rims, with only the top edges catching the key. At ×3 (`R7_D_shift_point_blender_gain3.png`, `rim_gain_sheet.png`) they are crisp bright lines and still clean. This is a data point for the build chat's check (b) and the kit's studio intensity.
- **Limiter (E):** the fused island-to-card neck reads as one glass piece.
