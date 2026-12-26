# GlyphDotMatrix board r6: fresh cold read (orch-reviewers, 2026-12-09)

New packet `D:\FH6\blind\7501` (the `--view cockpit` crops of the four states, neutral names, shuffled; no brand mark in the frame), read by a new `cold-reviewer` (Sonnet). The key is in `blind_key_7501.txt` here. Yes/no only.

| Packet | State | Read | Truth | Yes/no |
|---|---|---|---|---|
| glance_01 | 03 redline | gear 5, speed 214, lights all lit, limiter | 5, 214, limiter | **yes** |
| glance_02 | 01 idle | gear N, speed 0, dark, low | N, 0, low | **yes** |
| glance_03 | 04 drift | gear 3 (**guessed**: "reads like an 8 or a 3"), speed 96, mid | 3, 96 | **yes, but guessed** |
| glance_04 | 02 cruise | gear 4, speed 118, dark, mid | 4, 118 | **yes** |

- **Gear and speed read cold in all four states: yes.** The r5 errors ("118" read as "18", "3" read as "5 or 6") are gone.
- **Still open:** the round-top "3" was a guess (3 or 8), and the reader said the "N" can read as 0 or 4 at a quick glance. The reader named the 5x7 gear as the least clear piece and smaller than the speed.
- Other cold notes (no answers here):
  - the PI and DRIVE panels and the power-curve labels are illegible or dim;
  - the rev-scale numerals are dim (static print, pending TJX: static print rule);
  - in 04 the outer-only shift lamps disagree with a rev bar about 78% full.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.

## Lead · Design ruling, RL1 on the 11 super-dots (2026-12-16, asked by orch-retro)
**No. The 11 super-dots do not pass RL1. They fold into the bar.**
- RL1's check is to name the part of the form that carries each stage. On r6 03 the 64 x 3 dot bar already carries the revs, red zone included at 7–8. The super-dots are a straight row of round red LEDs on a separate black strip above everything: the exact "row of dots added over a form that already shows the revs" that RL1 and TJX's "instead of just dots" forbid. Sharing Signals in code does not change the picture the driver sees.
- The golden rule does not save them. RESEARCH.md lists them as a shift strip added for the dash, not a part of the reference display ("unconfirmed for the phone"), so they are a foreign device.
- They also fail RL13 as drawn: all 11 strobe in saturated red, far over 42 px.
- **Fix for r7:**
  - Drop the super-dot strip.
  - Build-up and shift live in the bar: its red zone lights from shift_rpm, and the leading column runs white-hot.
  - The steady cue at the gear is the HE-red gear-window rim you are adding (RL20).
  - The one strobe is a single ≤42 px element inside the dash's own form, for example the bar's last column or the limiter column's three dots at the 8 mark, white-hot on, with no saturated red (RL13). Limiter-off keeps the rim and the full red zone steady (RL4).
  - Use the freed space above the gear for nothing, or let the bar grow taller.
- Bring r7 to me for R0 with the on/off diff box.
