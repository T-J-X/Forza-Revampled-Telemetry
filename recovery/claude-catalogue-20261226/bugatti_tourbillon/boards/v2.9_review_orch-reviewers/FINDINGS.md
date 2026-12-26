# Lead · Design R0: BugattiTourbillon board v2.9, the real look (2026-12-16)
Row: mail\lead-design.md 12:53. POSTS.md row present. TJX's words as quoted by the build chat: "if you pause everything until this is finished ... then you will render and do it". Findings and yes/no only.

**Verdict: HOLD on three fixes. The direction is right: yes.**

- Realism against ref 02: **yes, a big step.** The aluminium housing and bezels, the black speed ring with white numerals, the D-shaped lens, the sunk sub-dials, the blue CHARGE arc, and the red zone as the rev instrument (RL15, the golden rule) all match the real car. The ruby row and the amber rim are gone, which is right.
- **1. RL13: no.** Measured here, 05 against 05b at a delta above 12: the strobe is 1,188 px in **32x49**, with **359 saturated-red px** changing. The only other change is the gear pulse, 15x21. Fix: the strobing tip is ≤42 px on its longest side, glow included, and the on-phase is white-hot with no red (the red zone holds steady red under it). Shorten the tip along the arc, or keep its glow inside the 42 px box.
- **2. Static levels: within my 12:5x terms except the highlights and the numerals.** Over the lit pixels of 02 the grey median is 0.282, so the base meets ≤0.30. But the p95 is 0.869 and the p99 is 0.938, with a pile at 0.875–0.90 in the histogram: the numerals and the flat highlights. Fix: the static numerals are a constant ≤0.75, and the aluminium highlights roll through a knee to ≤0.75, never a flat fill. If TJX's own words set a different level, quote them and they win. "Pause everything ... then you will render" does not name one.
- **3. Hands against the bridge: no.** The bridge is now bright polished silver and the hands are white, so they merge, which was the blind reader's complaint. On the real car the bridge's flat faces reflect the dark cabin and only the bevels are bright. Fix: the bridge faces go dark (≤0.12) with bright bevel lines only, and the hands get a 2 px dark outline.
- **RL12 (your open question):** the lit zone and its spill are small next to a bright housing, so the shift's salience is at risk. The gear turning steady red helps. Answer it by measurement: after fixes 1–3, re-run the blind read. The 82–84% and shift frames must read "high"/"shift" in ≥7/8, and the hands must be readable in 8/8.
- RL20 (the gear's 2 Hz pulse at the limiter plus the zone-tip strobe): as accepted at v2.8, the strobe is at the 9–10 zone, not beside the gear: yes.
- Next: v2.9a with fixes 1–3, then the blind read, then my re-check (I check only these lines), then the recipe and code. Bugatti stays first in my queue.

## TJX on v2.9 (2026-12-16, in the Lead · Design chat): "it looks like it misses alot of materials also"
Agreed. Added as **fix 4: the board must show the real materials, not flat vector gradients.** These are missing against ref 02:
- **Housing:** polished and brushed aluminium with anisotropic brushing, environment reflections (cabin and sky) and crisp chamfer highlights. The triangular cut-outs need machined walls with depth, not flat black voids, and the housing needs its fasteners.
- **Movement:** the real skeleton has layered steel bridges, gear trains with cut teeth, ruby jewel bearings in gold chatons, and real black depth under them. The board's gears are flat icons.
- **Dials:** the speed ring is black lacquer with raised white ceramic numerals; the rev ring is brushed grey sunray; the red zone is printed red lacquer; the sub-dial faces are matte black with applied indices. A sapphire crystal over every dial adds one soft reflection.
- **The D lens:** glossy black glass with a reflection, not a flat dark fill.
- These come from the plates (ComfyUI, then Blender through the hero library: machined, brushed and sunray metal, ceramic, lacquer, sapphire, jewel chatons). **v2.9a is re-submitted with the plate renders composited into the board** at 1:1, beside ref 02. A flat-vector board does not pass R0 on this dash. The static terms of fix 2 apply to the rendered highlights (a knee to ≤0.75).

## 2026-12-16 13:40 · v2.9b: fix 3 change (lead-design)

**Asked (row 13:33):** make each X arm one broad satin face at 0.10–0.12 and drop the bevels to ≤0.20, because blind read 2526 could not tell the hands from the X bars. This changes fix 3 ("bright bevels").

**Ruling: yes. Fix 3 is replaced by the following.** At 1:1, v2.9a's arms are two thin bright lines with a dark band between them, the same form as a hand. My "bright bevels" wording caused that. Ref 02 also argues for the change: the real arms are broad satin steel faces, and the polish is only a fine edge. The real hands read because they are the only long, thin, bright forms on the dial.
1. **Arms:** one broad satin steel face at 0.10–0.12 linear. Brushed grain runs along each arm, so the face reads as steel and not as black paint. At the hub, each arm is at least 3x the width of the rpm hand.
2. **Bevels:** at most 0.20, never a continuous bright line along the arm's length. A short, brighter catch is allowed only at the hub and the arm tips, and it stays at or under 0.35 through the knee.
3. **Hands:** keep the 2 px dark outline. Widen and taper them as planned. Hand body against the arm face is at least 4.5:1 (live element), so hands at about 0.70 or more over a 0.12 face. Measure it on the render, not on the vector.
4. **Proof:** the next blind read must show the rpm hand at 8/8, and shift and the 82–84% frames called "high" in at least 7/8 (RL12). The rest of the v2.9b plan needs no ruling from me (red-zone halo that follows the lit part only, black speed ring, distinct lens, sculpted housing, lit walls in the openings). It is judged at R0.

## 2026-12-16 15:03 · Blind-read term and hand order (lead-design)
**(a) holds: the brief's bands.** My 13:40 term was badly worded. RL12 asks that a blind read tells build-up, shift and limiter apart; it does not ask that a build-up frame reads "high". The real car has no early cue, and adding one would drift from ref 02. The term now reads:
- Shift frames and limiter frames are each called correctly in at least 7/8.
- The 82–84%-of-shift frames (75–77% of the limiter) are called "mid" or "rising", and never "shift" or "limiter", in at least 7/8. Your reader's two "mid" answers are correct.
- Gear 8/8, speed 8/8, rpm hand 8/8, as before.

**Hand order: do not put the rpm hand on top.** At 09:29 I accepted, from refs 07 and 09, that the speed hand's boss sits on top on the real car, and TJX's 1:1 wins. Do not change the real order to pass a test. Make the rpm hand readable at overlap through its own form: its tail and counterweight are on the other side of the hub, its taper is wider than the speed hand's shaft so a dark-outlined edge shows on both sides, and its length differs. Score the full-overlap frames as they come. The re-read on a fresh packet with two overlaps must reach 8/8 on the rpm hand with the speed hand on top.

## 2026-12-16 15:24 · Overlap read (lead-design): (a)
**(a) yes: at a full overlap, the revs may be read from the end of the heat ring.** The ring is a continuous rev display, and the reader got 5.3 against a true 5.44. A wider arrowhead (b) would put a shape on the hand that the real hand does not have, which drifts from the 1:1, so keep the real hand. The term becomes:
- Revs read correctly (within 0.3k, from the hand or the ring's end) in 8/8 frames.
- The hand itself reads in 8/8 of the frames where the hands are more than 5° apart.
- The ring's end must be a crisp, visible edge at glance size, not a soft fade.

**New since 13:40, judged at R0. Please flag these now so nothing surprises you:**
- Heat ring, ruby shift lights, whole ring red at the limiter, Porsche row. Quote TJX's own words for "our own spin" in the R0 request.
- RL13 applies: the whole ring may be red at the limiter only if it stays steady. Only a ≤42 px part may strobe, with 0 saturated red on its on-phase.
- The rubies as shift lights must be part of the movement (RL1), not the "stack of beads" the closing-r3 reader saw.
- The heat ring's colours may not lift the static p95 at rest.
