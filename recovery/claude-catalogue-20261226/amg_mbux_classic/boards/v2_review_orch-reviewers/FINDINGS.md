# AmgMbuxClassic board v2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only.

## Spot-check by orch-reviewers

- `probe` of `02_mid_cruise.png` puts every lit pixel inside y 1515–2160, and nothing above.
- So the seat's region figures (sky "y 1100–1360", badges "y 1368–1388") are not 4K-frame coordinates, and could not be reproduced.
- Over the cockpit envelope (1200,1515 1440x560) the hues are blue 60%, red 22% and violet 10%. No green bucket shows.
- **The green "AWD" badge below is therefore not confirmed.** The submitter should look for it; if there is one, make it a non-green tone.

## v1 findings

| Item | Held |
|---|---|
| 1. Light-blade needles with afterglow | **yes** |
| 2. Lit red sectors | **yes** |
| 3. Sky fades to black, rpm-driven brightness | **yes** (still dimmer and bluer than ref 02, which has lit cells and violet bokeh) |
| 4. Thin red shift bar, never green | **yes** (the live strobe is stated on the notes board only) |
| 5. Idle N at 7:1 | **yes**, 14.9:1 (was 5.6:1) |
| 6. Placeholder removed | **yes** |
| 7. Separation from TrackPace | **partly**: the R N D column helps, but an M badge is still drawn at the bottom right |
| 8. Rendered glass-tube dials | **no**: vector rings with a gradient, with no lens or glass depth |

## Request questions

- **Q1, real AMG light:** partly. The blades and sectors read as light; the dials are flat.
- **Q2, its own idea:** yes. The light level is 0.40 + 0.60 × rpm/8700.
- **Q3, the strip:** yes. It is dark below 82%, then a red ramp.

## Gates

- **Gear:** 14.9–18.2:1. **Speed:** 6.7–7.5:1. **R N D:** 9.7–10.3:1. All yes.
- **Labels:** static 0.184–0.196, yes. Their glance contrast was not measured (interim 2.5:1, pending TJX: static print rule).

## New

- R and N in the gear column are very dim, so only the current letter reads.
- A green AWD badge was reported but is not confirmed (see the spot-check).

## TV lines

**TV1, TV3:** no. **TV2, TV5:** partly. **TV4:** yes as a board. **TV6:** not yet.

## Hold

**Applies:** item 8 is the dial-plate gap.

## v2.1 (submitter's figures, not re-gated, 2026-12-09)

- The green AWD chip was real; it is now grey. The M chip is removed.
- R and N are now weight 700 at 32 px, static, 2.9:1, a pass on the interim 2.5:1 (pending TJX: static print rule).
- The hold for the dial plates (item 8) stands.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
