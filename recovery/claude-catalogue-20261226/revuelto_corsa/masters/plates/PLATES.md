# RevueltoCorsa plates: the recipe (prepared 2026-12-16, not rendered)

Recipe: `tools/asset-forge/src/recipes/revuelto_corsa.rs` on branch `claude/dash-revuelto-corsa-db63c0`. It renders only after Lead · Design passes board v3.1 (orch-supercar, 11:50), and only on the local 3070 through `gpu-lock` (rule 15).

Command, while holding the local lane:
`cargo run --release -p asset-forge -- --masters revuelto_corsa build --set revuelto_corsa`

## 1. Tile material: the shared forged carbon (revised 2026-12-16 for Lead · Design Q2)
- Lead · Design asked that the hex carbon read as forged hex weave at 1:1, with a clear-coat sheen. The tiles now use the scrim's shared forged-carbon tile v3b: its layout plus a per-flake fibre-direction map (Tools · ComfyUI, `fc3.py` seed 93001), which has passed the asset check and which Gt7CockpitPro uses.
- Material: `mat::forged`, levels 0.004..0.20, flake anisotropy 0.85, clear coat at roughness 0.06, one repeat per 700 px.
- The SDXL bead-blast macro is dropped. Four SDXL forged-carbon rounds failed the asset check before (A4, A11).

## 2. Blender: two plates (Corsa, Strada), 3 key azimuths each
- Cycles at 192 samples, ortho at 2 px per 4K px over the cockpit envelope, box-filtered to 1:1 (`plate_<look>_<i>.png`).
- **The hex bowl.** About 1,000 raised hex frustums: a chamfered top at 80% of the base, 3 px tall. They use the board's bowl mapping, with cells growing and foreshortening toward the rim. Their bases and tops follow a recessed paraboloid with a rim tilt of about 11°, so the rig lights the upper faces and leaves the lower lips dark. They stand on a 2x2 twill web (ref_01's under-pattern). The centre under the gear is faded to black after the render, with the board's vignette.
- **The rev limiter's light guides (built into the frame).**
  - Hardware: clear PMMA rods, unlit, in polished black-chrome channels 12 px wide.
  - Corsa: the Y's two chamfers, the arms along the keyline, and the crown.
  - Strada: the bracket straights, the hug arcs, the up arcs and the crown ring at r 279.
  - The kit draws the stage light inside the rods.
- **Other parts:**
  - Black-glass slots for THR/BRK, plus Corsa's tyre slots (44 px off the chamfer) and power slot.
  - Corsa: the G ring.
  - Strada: the dial's piano-black face (r 262) in a black-chrome ring, and two side wells (r 118).
  - Knurled (reeded) gunmetal rotors with spun caps at the bottom edge.
- **Guard:** the build refuses a plate whose static light p95 is over 0.20 (RL18).

## Departure (D8)
The crown guide sits 28 px outside the Corsa arc, not 40 px. At 40 its top edge was 2 to 9 px above the cockpit envelope (y 1515). The code draws the crown on the same radius.

## After the render
Tools · Asset check gets an INBOX row with the macro master and the six plate masters, before code uses any of them. The posts are P3 (ComfyUI) and P4 (Blender).
