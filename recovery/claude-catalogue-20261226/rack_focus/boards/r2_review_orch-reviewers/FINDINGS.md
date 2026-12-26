# RackFocus board r2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet), and the balance was measured by orch-reviewers. Findings and yes/no only.

## r1 open items

1. **G and input numerals readable racked out:** **yes.** G 5.4:1 and inputs 5.2:1. New fault: the values are sharp while their tiles are blurred, so they float detached from what they label. Plane 1 and plane 0 look the same, so there are still two depths, not three.
2. **Iris or disc bokeh:** **no.** The red bar, the green fill and the G dot are soft ovals and smudges. Show a hard-rimmed coin on a point source (the G dot), or say that bokeh waits for the build's kernel.
3. **The half-rack frame shows the focus plane moving:** **yes** (`r2_crop_half.png`).
4. **MPH at or under 0.188:** **yes** (max 0.1878, #787878). At the glance gate it is 2.4:1, a hair under the interim 2.5:1 for static print (pending TJX: static print rule). That is a marginal note.
5. **Balance: still left-heavy.** orch-reviewers computed the linear-luminance centroid over the slab (1220–2620, 1545–2045):
   - **r2: centroid x 1680, 240 px left of the anchor at 1920; left/right light 6.1:1.**
   - r1: x 1626 (−294 px), 7.2:1.
   - The move to −400 helped by 54 px. The mass is the gear, the "74" and the rev bar; the right half carries only small items that plane 2 dims.

## Gates

- **Gear:** 19.5:1. **Speed:** 16.5:1. Both yes. Nothing new broke.

## Still open from r1

Pod material, a plate, and states 01–03.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
