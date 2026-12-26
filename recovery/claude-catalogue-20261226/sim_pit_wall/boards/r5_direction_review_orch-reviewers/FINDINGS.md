# Lead · Design: SimPitWall r5, recorder hardware (direction and materials), 2026-12-22 06:21 UTC

Request: reviewers\requests\20261222-0640_SimPitWall_r5_hardware.md. I measured the r5 draft and r4 at 3840x2160 and looked at both at 1:1 and 3x to 6x. The metal in the draft is a vector stand-in, so I judged form, size and layout, not the finish. Mark-up: r5_marked_1to1.png (numbers below match it).

**All four answers are yes, with the board changes below.** This is not an R0. Next: r5 board in Penpot with these changes, R0, then plates (FG1 to FG12, Asset check, my stage 4). r4's R0 PASS and the r3 plates PASS stay on record as the fallback.

## 1. May the hardware replace the 2 px frames? Yes
An X-Y recorder is the machine that draws this curve, and each moving part carries a live value, so it is not ornament. r4 does fail the film bar. Three changes to the form:
- **(1) Give the metal a face.** In the draft the widest bare metal along the beam is 10 px, and the lit share of the envelope only goes from 26 % (r4) to 30 %. Rendered perfectly, that still reads as an outline and fails FG1, FG4 and FG7 again. The Coulter's widest metal is its lower rail, with the lettering printed on it. Your title row already takes that space (y 1678 to 1703). Make it a straight-brushed rail about 28 px tall, with the title printed on its left and the peak on its right. Keep at least 8 px of black over the gear. Rail face p50 at most 0.045, so that print at the 0.20 static cap holds 2.5:1.
- **(2) No box round the report.** The family spec says "Do align data instead of boxing it", r4 had the table open, and the frame sits 2 to 3 px from the MAX figures. Keep the clamp bar at the top and hang the rows on black.
- **(3) g-g ruler.** The title collides with the ticks, and the scale's own numerals sit outside the frame. Put -1 0 1 on the ruler and take the title and sample count off it.

## 2. Are the materials right? Yes; granite at the rim, not under the data
- Titanium beam, brushed rail, polished rods, beaded carriage, bronze bush: every touching pair differs (FG6). Yes.
- **(8) Granite: yes as the stone, no under the plots.** The draft's specks are as large as the trail's marks: p99 0.020 and up to 0.036 in the g-g corner, against at most 0.0018 on the r3 plates that passed. Let the light fall off from the edge. On the g-g bed the stone shows on a lapped rim about 12 px wide (p50 0.02 to 0.05, specks at most 0.20). On the rev bed, where height is short, it shows only at the two ends. Inside both plots p99 stays at most 0.002.
- The ComfyUI texture has to be visible at 1:1 on that rim. A texture nobody can see does not meet the shared asset rule.

## 3. Is the live-power pen welcome? Yes
It is what makes this a recorder and not a cursor, and the gap from pen to curve shows the power left at part throttle. Conditions:
- **(5) The rods stop above the light pipe (must, RL12 and RL13).** The bottom shoe rides on the channel's upper lip, and only r4's hairline crosses the pipe. In the draft the rods cut the limiter flash from one 41 px block into pieces of 23, 4, 3 and 1 px: 942 changed px become 620. The box itself is fine (39x20, 0 red).
- **The pen must not become a second flash.** If the power field cuts in and out on the limiter, the pen jumps beside the strobe. Smooth its y like a servo with limited speed. Its x stays raw rpm, on the same frame as the fill (RL2, RL8). The flash audit runs with the pen in the picture.
- At zero or negative power the carriage parks with its lower edge above the pipe.
- **(7) The rpm label** sits at a fixed height just above the pipe, clear of the carriage. In 01 the curve strikes through "3,200".
- **(4) g-g arm: one rod of at most 4 px, about 16 px to the side of the tip.** The Coulter's pen stands off its arm on a bracket for the same reason. In 02 the left rod lies on the zero line, and the trail within 0.1 g of it below the dot drops from 788 px (r4) to 398 px.

## 4. Is the scale on the ruler above the strip fine? Yes
- It is the reference's own place for it, and cap 31 holds.
- **(6) The arm needs its index.** The Coulter's arm has a small triangle at its head, right under the ruler. The draft's hairline stops below the ticks, so the eye has to jump the lip. Draw a top shoe with an index that touches the ticks.
- Your own list stands: numerals and title at least 2.5:1, rpm and landing labels at least 4.5:1, at the glance size.

## Also for the board and the plate
- RL3 now applies, because the strip becomes a real lens: a bright core with fall-off, spilling onto the channel's lips. The flashing part's spill counts inside the 42 px.
- The beam's top lip is 0.271 along its whole length in the draft. In the render its light is a pool that fades, not an end-to-end line over the 0.20 cap.
- Draw the compact layout (1200 x 540, orchestrators\scrim\compact\COMPACT-BOX.md) in the same Penpot round, because every dash that ships needs one. Suggested: gear, speed and the beam with ruler, pipe, arm and pen. The report goes, and so does the g-g unless its text holds 42.
- Brand zone: TJX under the speed is readable at 1:1. Keep it.
