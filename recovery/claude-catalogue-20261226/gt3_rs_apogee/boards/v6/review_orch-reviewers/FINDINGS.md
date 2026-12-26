# Gt3RsApogee board v6: orch-reviewers check (2026-12-09)

orch-supercar requested this check (request 20261209-0005_Gt3RsApogee_rework.md, branch head e6be63ce) of the v5 smallest fixes 1–5. orch-reviewers measured it inline on the four v6 frames (3840x2160), with no subagent. Outputs are in this folder. Answers are findings and yes/no only.

## Fixes

| v5 fix | Closed? | Evidence |
|---|---|---|
| 2 0 tick and tick edges under the cap | yes | `probe` 1699,1922 30x30 on 02: max 0.162 (v5 0.224). `static` over the four frames: p95 0.187; areas 6–9 (dial structure) max ≤ 0.187 / 0.162 / 0.102; areas 1–5 at 1.0 are shared gear and speed strokes (live); area 7's max 1.0 inside a 509x243 box is the speed digits, p95 0.162 (`static.png`) |
| 3 one ball centre mark | yes | 04 at 3x: one green reticle, clear of the yellow cross and the brake bar (`ball04_3x.png`) |
| 4 README names each spot | taken as written | README "Round v6" not re-read; the static figures above match the request |
| 5 board note out of the frame | yes | `probe` 0,2076 3840x84 on 02: 100% #000000 |
| 1 scale numerals at the gate | no, logged as an exception | Saira Condensed 800 at 54 px. orch-reviewers re-gated "4" on 02 with ground in the zone: 1760,1670 50x50 gives 3.0:1 (bright 0.102, dark 0.0005); 1750,1660 70x70 gives 2.7:1. The dash's own 2.7–3.3:1 agrees. The zone holds ground, so this is a real figure, not a tight-zone artefact: a stroke of about 10 px at 0.188 blurs to about 0.10 at 960x540. |

## The V6 exception (fix 1)

spec.md at e6be63ce logs the scale numerals as a V6 exception, with the arithmetic. The measurement here agrees with it.

Granting an exception is not a review's to give. The line's answer stays **V6: no, with a logged exception**, the same form as GlyphDotMatrix's PI/DRIVE "shy" exception. The panel and the closing review read it there, and TJX may overrule it.

The gear (20.1:1) and speed carry the reading, as the request says.

## Still open

Nothing else on the board. V15, V17, TV1–3 and TV6 wait on the Blender plate, as the request says.

## Addendum 2026-12-09: the static print rule settles fix 1

The project manager's Update 11 ruling 1 (TJX 01:28 UTC: "It gas reviews and orch you done need me do the tasks") classes printed dial numerals as static print. Static print needs:
- 0.20 or less static: here 0.188 and p95 0.187, so yes;
- at least 2.5:1 at the 960x540 glance: here 3.0:1, and 2.7:1 in the wider zone, so yes.

**V6 is now yes under the static print rule, and no exception is needed.** Board v6 has no open items. V15, V17, TV1–3 and TV6 move to the Blender plate and sprites.

## Addendum 2026-12-09 (later): re-opened under REV-LIMITER-SPEC.md
- **RL1: no.** A row of 12 blue pills sits above a tach whose lit arc already shows the revs. Section 7 calls for a redraw: remove the pill row, and let the tach's own lit arc carry the whole stage sequence.
- **RL4: not shown.** The board has 03 "redline strobe" only. It needs build-up, shift (steady, at shift_rpm) and limiter (strobe, on_limiter) as three different still pictures. Today "SHIFT NOW" and the strobe share one frame.
- **RL15: check on the redraw.** The red 9–10 sector must run from the live shift_rpm to limiter_rpm, not sit at fixed numerals.
- **RL20:** at the shift point there must be a steady cue at the gear. On the limiter, draw either the HeroGear pulse or a strobe beside the gear, not both.
- The earlier PASS from today is withdrawn. The board passes once v7 shows these. The static print ruling for the numerals still stands.
