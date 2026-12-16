# HANDOVER: Dash · SynthwaveOutrun (catalog row 20)

**Chat / branch:** `claude/dash-synthwave-outrun-0958a3` (cut from `claude/orch-retro-7267b8`)  **Board:** R3 passed (spec 490420ef)  **Result:** in progress

## Frozen expectations (fh6-visual-review step 1, written 2026-12-16 before the first render was opened)

### Rank order
1. The gear (italic, white ink on its dark pad, in front of the sun) and the crown (16 cells across the top of the screen).
2. The speed: chrome italic digits, right, the bands cut at the horizon; its unit under it.
3. The sun's slats and the horizon line.
4. The grid, the ridge, the ODO and the LAP or power readout.
5. The logo zone and the housing.

### Feature inventory (benchmark Out Run 1986 on its raster monitor; hardware Toyota Electro Multivision 1985; board R3), with tolerances
| # | Feature | Expected | Tolerance |
|---|---|---|---|
| F1 | Screen | 1400 × 520 cockpit, 1700 × 384 hood, opaque black, rounded corners | ±2 px |
| F2 | Horizon | y −40, full width, 1 to 3 px, pink-white | ±1 px |
| F3 | Sun | half disc r 170 (126 hood) on the horizon, 14 horizontal slats, magenta base to amber cap, gaps narrowing upward | ±2 px; 14 exactly |
| F4 | Slats at idle | exactly 1 lit, at or under 0.2 relative luminance; the rest a faint ghost | exact count |
| F5 | Slats at the shift point | all 14 lit, a full disc | exact |
| F6 | Crown | 16 cells, 8 white, 3 green, 5 red, left to right, centred, under the screen's top edge | exact count and order |
| F7 | Crown on the limiter | all 16 in the shift lamp, strobing 10 Hz, 3 frames on / 3 off; nothing else flashes | exact |
| F8 | Grid | lane lines converging on the horizon's centre (bending in a curve), cross lines in the 160 px band (118 hood) under the horizon, spacing growing toward the viewer, dim teal; amber under the brake | geometry per the maths row |
| F9 | Ridge | a low wireframe either side of the sun, x ±(200..700), flat in the review states (no elevation data) | ±4 px |
| F10 | Gear | Saira Condensed 800, cap 207 (148 hood), italic 10°, centred at (0, 81.5) | ±3 px |
| F11 | Speed | Saira 800 italic 12°, cap 102 (95 hood), right edge x 620 (640), chrome bands with the break at the horizon | ±3 px |
| F12 | ODO, LAP or power | Saira Condensed 800 at the screen's bottom corners, warm amber and white, dimmed to the static cap | ±4 px |
| F13 | Tube | scanlines every 4 px, slot mask visible at 1:1, bloom on bright parts, a faceplate reflection and dark corners | visible at 1:1, not only at 3× |
| F14 | Housing | the Blender ABS recess round the screen in the cockpit (two light keys); a flat black bezel on the hood | inside the envelope |

### Key frames
Idle 0-9 (one slat, crown dark); pull in 3rd 10-29 (slats and cells fill; the full disc and all cells steady once the shift point is passed); limiter 30-41 (only the crown strobes, the horizon steady and wider with its halo); upshift to 4th at 42 (new gear repainted by a scan band over 2 frames, a pulse runs out along the horizon); pull in 4th 45-59.

### TJX's rejection patterns to check against named crops
(a) a flat synthwave poster or modern UI that only hints at the period (the Retro wish); (b) textures visible only at 2× (scanlines or mask that vanish at 1:1); (c) one slab with blobs stuck on; (d) flat modern widgets instead of the "2027 future" bar; (e) the sun flooding the binnacle or flashing.

### Tolerance changes logged after freezing
None yet.
