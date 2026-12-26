# RackFocus: task

## Now

- Stage: board
- Board r6 (2026-12-16) is on hold at Lead · Design for the limiter only: all ten pods flash red, about 16,880 px. Its stage table, hood backing and cockpit over the plate passed. Board r7 is a draft.
- The dash's chat has been at work again since 2026-12-22. Look test 4 (07:22 UTC) gave plate v2 its form: a lens barrel with ten milled lamp windows and a jewel between lamps 5 and 6, the rev bar milled into struck obsidian, and sunk seats for the tyres, the pedals and the G dot. The r7 draft uses it (08:40, with stand-in lamps; 09:24, the limiter). No R0 request for r7 is on file, so no passed board shows this form.
- Pushed (`3e70d971`, 08:55 UTC, PR 174, draft): `rack.rs`, `revs.rs`, `tiles.rs` and `barrel.rs` with their tests, and the recipe of plate v2 for the cockpit, the hood and the compact box. `mod.rs` still draws the scaffold. `5be6ac36` (09:23) adds real hardware photos to RESEARCH.md and merges `main`, which brings GitHub's check; it was not pushed at 10:06.
- The full 2x set of plate v2 (18 scenes) stood 9th in the local lane at 09:29.
- Also on the branch, not on `main`: three cockpit plates v1, their ledger, the research and the `relief` input of the slab material.
- Passed: board r5 (Lead · Design, 2026-12-15); the cockpit plates v1 (2026-12-15: Lead · Design stage 4; Asset check, round 2). The plates are under the film bar of 2026-12-21, so plate v2 replaces them.
- Needs: Penpot and a review, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `ad1b3951` and corrected on 2026-12-22 from `8308603c`. The old ones are in `D:\FH6\dashes\rack_focus\archive\pages_2026-12-21\`.

## Next action

Finish board r7 from its draft, with every open point of item 1 on it, and ask Lead · Design for its R0 before the queued full set takes the 3070: until then no passed board shows the barrel. The limiter's part of the proof is posted. Still to show: a soft tyre at 3:1 or more, tiles with real values, and the logo on its ring at 1:1.

## Left, in order

### 1. Board r7: every open point in one round
Lane: Penpot, a review
- **Limiter:** 04L and 04Loff in both views and the compact box, ten steady red pods and one white-hot jewel. The draft has it: 34 x 34 px change, 39 x 38 compact, none of them red (posted 09:24 UTC). Its lamp lens is 52 x 28 px, a quarter less light than the settled 58 x 34: pass that here or narrow the lip.
- **Soft state:** the four tyres filled with their temperature colour, flat discs with no outline, the disc filter 16 px wider than the pedals on each side, both hood wings on the same frame, no part of a soft plane left sharp.
- **Form of plate v2:** the lens barrel as the top lip, the struck edges and the sunk seats, each next to a real photo, and the passed glass rim as the other choice for the lip. The tiles stay marked only at their corners. A form that is on no board needs Lead · Design's yes before its plate is rendered.
- **Tiles with real values,** in place of the board note: power in free roam and the lap in an event, as `tiles.rs` has it.
- **Compact layout:** the 1200 x 540 box, gear at cap 168, speed at 84, anything else that is read at 42.
- **Logo zone:** the recipe leaves a ring of 206 px at the barrel's right end for the car's brand. The Porsche wordmark is about 14 px high there and 11.6 px on r6: show that it reads at 1:1, or widen the ring.
Done when: the changed box on the limiter is 42 px at most with its glow and holds no red, a soft tyre stands 3:1 or more from the glass, and Lead · Design says PASS to all six.
- Done: no

### 2. Plate v2, all views in one render job
Lane: the 3070, a review
Beside film stills 03 and 06 plate v1 reads flat: scratched slate for polished glass, grey pills for lenses, and no hood at all. Plate v2 answers most of that. The recipe has all three layouts. Before its final render: light on the barrel's round body and on the stone's face, crowned lamp caps, and a blurred gear ring for the pull.
Done when: both views and the compact parts are rendered from one table, FG1 to FG12 are answered on a posted sheet with the film still, the real photos and our crop at one scale, and Asset check and Lead · Design pass them.
- Done: no

### 3. First build, with the pull and the tiles in it
Lane: the 3070, a review
Pods, gear, speed, bar and tiles over the plate, in both views and the compact box, from the four modules that exist. Tests: a 50 mm lens at f/2 focused at 5 m blurs a point at 2.5 m to 0.2525 mm; sigma is a quarter of that disc and 16 / T on plane 2; the ring's step per frame; every threshold and time in the state machine. Laps, tyre data, fuel and slip are decoded but not confirmed in the real game.
Done when: the tests pass; the renders match r7, sharp and soft, and gear, speed and pods are the same pixels in both; each tile shows a real value or is hidden, and the layout holds without it; the Porsche logo or the name TJX reads at 1:1; the direction check is posted.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the held limiter passes the flash audit with only the jewel flashing; the blind read is right with the data sharp and soft; tyre data reads mid-corner; the bench is inside the budget with the blur on; goldens match twice on WSL.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or, if it is no hardware or limiter gap, reported, and `MERGED RackFocus` is posted.
- Done: no

## While you wait

- Rewrite the pull in `rack.rs` so that its state is the ring in degrees. Tests: 93 degrees in 0.30 s, under 7 degrees a frame at 60 Hz, sigma 0.7, 2.4 and 8 px at the start, half time and the end, a turn back from any point. GitHub runs them at the next push.
- Finish the r7 generator before you take a Penpot seat: the row of lamps from the recipe's `Layout`, filled tyres, and disc filters in px (`filterUnits="userSpaceOnUse"`) instead of 10% of the group.
- Make the disc sheet: `ref_03` and `ref_08` at 3x beside r6's G dot, with the brightness across each. It is the evidence for r7 and for the direction check.
- Lay the photos that RESEARCH.md names since `fc3f9204` (an S4/i 50 mm barrel, struck obsidian from Lipari) beside our crops at one scale: gate A4 asks for a real photo of each material.
- Without a render: a test over a whole pull at 60, 120 and 144 Hz that no sharp gear ring moves more than half a tooth in a frame.
- Start `HANDOVER.md` with the departures from the brief: an iris pull, plane 1 at 2.2 px where the lens gives 4, no scale change, SPIN and LOCK for TC and ABS.

## Open questions

- **The top lip** (Lead · Design, on r7): the passed glass rim or the chat's lens barrel? The barrel gives the lamps a body and shows the pull on its rings. Against it: the brief says no frame, and at 82 px high and 1,320 px long it has the proportions of a rail; an S4/i is 125 mm long and 110 mm wide. The specialist's view: the barrel, if its round body can be seen at 1:1; if only its edges show, the rim.
- **The light of filled data when soft** (Lead · Design, on r7): 70% is settled and stays until then. A real pull holds its exposure; without the loss a soft tyre stands 4.6:1 from the glass instead of 3.5:1.
