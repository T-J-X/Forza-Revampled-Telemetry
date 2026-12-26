# AmgOneF1 board v8: how the pictures are made

- **Nothing in a picture is painted.** The hall, the numerals and the frame are Blender (Cycles) renders. Each light is its own pass, and the mixer adds the passes up in linear light with the state's levels. The kit can do the same at run time: one texture per pass, `BlendMode::Add`, the tint as the level.
- **Passes of the hall:** `amb` (dark room), `pool` (the light under the floor), `face` (the numeral's front), `ceil` (the lit channels), `seg01` to `seg12` (the light that each twelfth of the ceiling throws into the room), `head0103` to `head0920` (the light of the moving head at four places; the two nearest are mixed), `blade`, `next`, `prev`, `ring`.
- **Haze:** the wisps come from a ComfyUI plate; the beam and the curtain under the ceiling follow the revs.
- **The numeral** has a cell of its own, 260 x 330 px, so one hall serves every gear.
- **Live on top:** digits, ticks, the head's mark, brake and power, boost, the lit blocks of the ring. On the Penpot board they are live text and vectors.
- **Scale:** x = -590 + 1180 (e^(k r) - 1) / (e^k - 1), r = rpm / this car's limiter. 60 channels. k is 1.3 in everything rendered so far and 1.19 from the next pass on (measured on reference 13).

| File in `src\` | What it does |
|---|---|
| `glyphs3.py`, `chisel2.py` | the numerals: outlines from the font, then a chiselled solid with an even bevel from the exact distance field |
| `hall8.py`, `j8.json` | the hall and its passes, full and compact |
| `house6.py`, `h6.json` | the frame: dark polished edge, carbon lip, titanium plinth |
| `mix8.py`, `st8.json`, `st8c.json` | the states: levels, colours, haze; full and compact |
| `gen16.mjs` | the live layer: digits, ticks, lines |
| `glance3.py`, `lightsum.py`, `seq2.py`, `checks.sh` | glance test, light sums, the two flash sequences |
| `sheets.py`, `logos.py`, `oldnew.py`, `toboard.py`, `layers.py`, `serve.py` | the sheets, the before/now sheet, and the import into Penpot (`serve.py` hands the pictures to the plugin on 127.0.0.1:8765) |
| `strobebox.py`, `statp.py`, `half.py`, `allhalf.sh`, `st_th.json`, `st_tch.json` | the strobe boxes, the static parts, half-size plates, and all 16 half-size pictures with their checks |
| `comfy_haze.py`, `haze\` | the ComfyUI haze: three tries and the plate made from them (`wisp.npy`) |

## Newer than the board: what waits for the next pass (2026-12-22)

| File in `src\` | State |
|---|---|
| `mix9.py`, `gen17.mjs`, `st9h.json`, `st9hc.json` | the light of 11:20 UTC: white room at the shift, red room on the limiter, a pointer in every state. Mixed at half size on the plates of 09:55 (full layout only) |
| `hall9.py`, `chisel3.py`, `j9.json`, `run9.sh` | the scene for the next pass: finer floor, walls in one piece, slimmer ring and numerals, thicker boost rods. Previewed in part at half size (`p9a.json`, `st9p.json`), never rendered in full |
| `house9.py`, `h9.json`, `h9_t1.json` | the frame with a lower plinth, more room for the speed and finer carbon. Never rendered |

Not in any of them yet: the black over the top fifth and 7.5% at each side with the room moved down, a hall that ends in the dark without the housing, the scale's 1.19, blades with a short knee, clear brackets, a frame line with a dark side. The list is in `TASK.md` on the branch, the measures in `RESEARCH.md`, "The black border and what it moves".

`..\R0_draft.md` is the request for R0 with gaps for the final numbers; its text on the limiter is older than the red room.
Paths in the files are written with `%USERPROFILE%` and point to this chat's temporary folder: set them again before a run.
