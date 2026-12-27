# RevueltoCorsa board v2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only.
orch-reviewers spot-checked the static tick under the V apex with `probe` (1928,1994 10x18 on `01_idle.png`): #F2F2F2. It is still there and lit. Confirmed.

## v1 Open items

| Item | Held |
|---|---|
| 1. Arms clear, thin, lit; no green | **yes** (about 90–100 px clear by eye) |
| 2. Gear keyline without a halo | **yes, with a caveat**: the core is a pale pink fill (#D6C0C2, 0.56), a lit slab, not ref_01's dark core with a red keyline |
| 3. Lit perspective hexagons over carbon | **no**: a flat, even carbon-hex texture with a mild vignette, no perspective and no lit cells |
| 4. CORSA and HYBRID half-dials, e-power arc | **partly**: the half-dials are small and clipped, with tiny labels; the e-power arc is a plain 3 px cyan line |
| 5. Corner chamfers | **yes** |
| 6. Braking colour map | **yes** |
| 7. "9" readable at rest | **yes on the interim rule**: 2.9:1 (was 1.9) against about 2.5:1 (pending TJX: static print rule) |
| 8. Redline inside the red | **yes** (9,480 inside the 9,300 hatch) |

## Gates

- **Gear:** 11.4–11.7:1. **Speed:** 10.0–12.3:1. **Power:** 7.2:1. All yes.
- **Static p95:** 0.036, yes overall. **No** on the v1 tick under the V apex: 1932,1998, 1x10, max 0.888, still over the cap. Dim or remove it.

## Light and depth against ref_01 and ref_05

Better than v1, but still mostly flat vector:
- no lit hexagon bowl in perspective;
- no depth in the half-dials;
- no bloom from a lit source;
- a pale gear core.

## TV lines

| Line | Answer |
|---|---|
| TV1, TV3, TV5, TV6 | no |
| TV2 | partly (nearer AmgOneF1's flat-on-black) |
| TV4 | NOT ASSESSED (no sequence) |

## Hold

**Applies:** items 3 and 4 are recreation light and depth gaps. The Strada look is still open.

## Correction (2026-12-09)

The static flag at 1932,1998 is **not** the old V-apex tick. `apex_4x.png` (01) and `apex03_4x.png` (03) show the point inside the speed digits in both states: the right stem of "0" in 01, the strokes of "152" in 03. It is the four-state glyph overlap the tool warns about. Withdrawn; a sequence would clear it.

## v2.1 (AmgMbuxClassic, same day): see that dash's FINDINGS.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
