# ZNismoSport board R3 changes
Generator: D:\FH6\orchestrators\orch-retro\board-generators\zn_board_r3.mjs (from r2). Renders in this folder. Measured with visual-review.exe.

| R2 finding | R3 change | Measured |
|---|---|---|
| Static parts above 0.20 | Static numerals, ticks, labels, rings now #747474 / #6A6A6C / #6C6C6E; unlit tracks #232325 | `static` p95 0.175 (R2 0.913); lit-in-all-4 live pixels excluded by the tool's static/live split |
| ACCEL/BRAKE and TYRE red arcs always on | Unlit track neutral dim; live fill amber; red only for the live part above 82% (ACCEL 100% in 03, TYRE R 104C in 04) | yes |
| Outline panel | Both panel rects and the glass overlay removed | yes |
| Thin pink tach ring | 10 px light-filled rim (live bright pink + glow to the rpm, unlit dim #43202E), dark track band with hairlines, dim redline zone, live red only past 7000 | yes |
| Grey glyph Z | Drawn chrome Z (path, steel gradient, bevel lines, swoosh), dim and static | yes (inside the 0.175 p95) |
| 03 needle stub | Needle from the hub (r 14) to the rim, 4.5 px bright with dark keyline and glow | yes, full length in 03 crop |
| Pods gradient rings | Flat matte housing, deep brow cowl, black shade band, flat face, flat hub; no gradients or sheen | yes |
| Q1 gear vs ACCEL | Gear kept at real position (upper-left of ring, as ref_15's P), baseline 1815; ACCEL label moved down 15 px (twin cy 1960); gap about 50 px | yes |

## Contrast (glance 960x540)
- Gear: 18.1 to 19.8:1 (need 7:1) in all 4 states.
- Speed: 17.0 to 18.0:1 (need 4.5:1) in all 4 states.
- Strip: 4.5:1 (03) and 4.4:1 (04), need 3:1. In 01 and 02 the strip is unlit and reads 1.4:1, which is the unlit state, not a regression (R2's 3.2:1 there came from the outline panel's edge inside the zone).

## Not fixed / caveats
- The chrome Z has no lens flare beyond the dim wash and flare ellipse; ref_15's real chrome logo is for Blender or ComfyUI.
- Unlit strip segments in idle and cruise are at 1.4:1 by design (off state).
- `static` ran on 4 pictures only, so shared live strokes can count as static (tool note).
