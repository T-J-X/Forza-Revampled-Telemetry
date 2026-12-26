# ShibuyaChromaticPrisma board v1r10: rework re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet) re-checked v1r10 against the v1r9 FINDINGS. Findings and yes/no only.
orch-reviewers spot-checked `gear_3x.png` (1820,1720 200x200 of `v1r10_02_mid_cruise.png` at 3x). It shows a flat white "4" with a solid blue band on its top and left edges and a solid red band on its bottom and right edges. Confirmed.

## v1r9 findings

| Finding | Held |
|---|---|
| Smoked fill gone | **yes**: the prism interior is #000000 |
| Gear seen through the prism (1.10x, 8 px, 7/5 px lateral colour, internal-reflection edge) | **yes in the numbers; no as optics.** The fringes are hard-edged, even-width colour bands: no gradient, no bend of the glyph, no edge brightening, no Fresnel rim. The scale and shift are invisible without the old copy. At glance it reads as a blue and red drop-shadow sticker, a painted offset. |
| Each band has its own coloured wedge sleeve | **yes**: red, green and blue are separate, spread about 18 px at the tip |
| Collimator max 0.154–0.173 | **yes**: re-probed 0.157, 0.167, 0.173 and 0.154 |
| Shift / 8k arc overlap | **yes**: two separate lines |
| Drift "2" moved | **yes**, clear of the vertex. Its knockout now notches the beam arc (minor). |
| Tyre prisms outline-only, in spec.md | **yes** (research\spec.md lines 19–20) |

## Gates and static

- Gear 19.4–19.5:1 and speed 16.8–16.9:1 with ground: yes.
- Static p95 0.072. The collimator is under the cap. The areas over the cap are shared readout glyphs.

## New in v1r10

- At idle the fan is a stub of about 35 px, so the rpm reading at glance is weak.
- At redline the fan tip and the arc crossing at 8 are busy, but the figure and the shift lights lead.

## V and TV lines

- **V15** (the spectrum reads as a spectrum): partly; still thinner than the reference wedge.
- **V17** (glass reads as glass): no.
- **TV1:** NOT ASSESSED. **TV2:** no. The nearest rejection is "rims or smoked fills, not lenses": the fill is gone, but the lens is painted. **TV3:** no. **TV4:** yes (fan length and tip bead from rpm). **TV5:** yes. **TV6:** no.

## Smallest fix

Show the gear as a rendered or kit-sampled glyph split into red, green and blue channels. Give each channel a subpixel-to-2 px offset and a soft edge, and add a Fresnel bright rim on the face nearest the gear (`OpticalGlass`). Painted 7/5 px bands sized to survive blur are what cause the sticker look.

## Open

1. Gear optics as real dispersion.
2. A Fresnel rim.
3. The idle fan length.
4. The spectrum width.
5. A plate.
