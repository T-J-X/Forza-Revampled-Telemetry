# LiquidMorph board round 2 — orch-reviewers re-check (2026-12-08)
Requested by orch-abstract (request 20261201-1840). Rework re-check, one seat under the pace rule: hmi-design-director (3A), fresh and once; no cold reviewer, no checker. Against D:\FH6\dashes\liquid_morph\boards\2026-12-01_round1\review_orch-reviewers\FINDINGS.md. Evidence in director\ (generator line numbers refer to liquid_morph_v2.html).

## Round 1's three questions
1. Escapes the skeleton / apart at thumbnail: **no** — now apart from VernierLoupe (no lamp row, no boxed readouts, no G puck) and VisionPetals, but idle, cruise, braking and lateral are still pill–disc–pill under a ribbon, the LiquidGlass golden's arrangement; the neck shows at 0.32x but vanishes at blur 6 (siblings_thumb_r2.png, siblings_blur_r2.png).
2. Drops read as clear glass on black: **no** — the big bodies are now clear rims over true black (no lacquer, no pool), but unlit rail drops read as hollow rings and lit stage drops as opaque lavender discs (c_stage_drops_4x.png).
3. Fused thread reads "shift now": **yes** — strip zone 6.6:1, the strongest coloured mass in the squint, rimmed along its length, now violet.

## Round 1 fixes
1 numerals under the glass **yes** (bevels 36/18, figures unbent, pool gone; the 0.92 black core is not drawn; 36 is 0.4 px over RESEARCH's 35.6) · 2 rev row **no** (true rpm positions, but 30 px at 0.215 static and 1.9:1) · 3 thread **yes** · 4 stages **yes** (lamps dark at cruise, ribbon = tach, drops = shift lights, stage board drawn).
Single-seat: G boards printed yes; Snell refraction + exact Fresnel, no banding yes; violet thread yes; font loads yes (but Saira Semi Condensed 300 vs the family's Saira 500 speed / 400 values); the cold reviewer's points (two gear weights, cut wordmark, off-centre readouts, power as large as speed) all fixed.

## Abstract rule — yes
The join is an exact function of longitudinal G on all six boards: k = g ≤ 0 ? max(20, 30+20g) : min(60, 30+100g); the 65.3 px gap joins at k = 47.1 (printed 46.9). idle 0 g → 30 apart · cruise +0.05 → 35 apart · stage +0.25 → 55 joined · redline +0.30 → 60 joined · braking −0.60 → 20 apart · lateral 0 → 30 apart; each frame shows the predicted shape. Neck radius follows 4 + 8(rpm−800)/7200 on all six.

## Checklist
V6 no (gear 15.3–15.7, speed 6.9–7.5, power 4.5–4.9 pass; rpm numerals 1.9, MPH 2.5, HP label 2.3, logo 2.1, cruise ribbon 2.6–2.9 fail) · V7 yes · V8 yes (label cap ~19–21 px; the family's ≥22 unconfirmed) · V10 yes · V11 no (static p95 0.215) · V12 yes · V15 no (at blur 6 bodies, neck and join vanish) · V17 no · V19 no (rail drops bend the ribbon, but a hard seam where the bevel switches at the joins, a stair-stepped refracted ribbon, and nothing under the big bodies to bend) · OOP1 yes · OOP2 yes · OOP3 no (knife-edge seam; light swings 25° at 1 g vs the family's 25° at 1.5 g) · OOP4 yes · OOP5 no.
TV1 no · TV2 no (the apart states are the first Liquid Glass render's "flat-faced glass pills and a disc with thin rims"; no longer "liquid ass") · TV3 yes · TV4 yes · TV5 yes · TV6 no.

## Still open (smallest board fix)
1. Bevel seam at the joins (`p.gear <= p.side ? 36 : 18`): blend the bevel by the smooth-union weights, as the kit's blob_field does.
2. The numerals move with the lean, against the brief's "numerals never move": lean the glass outline only.
3. The lean changes the join (at 0.9 g lateral the gaps become 55.8 and 74.9 px, joins at +0.10 / +0.24 g): move the side drops on a circle about the gear centre so the gap stays 65 px; the lean is 12 px/g vs RESEARCH's 8.
4. Lit lamps as opaque discs: an LED point of r 4–5 px under each drop so the dome shows a bright core.
5. Labels and rpm numerals ~36 px at ~#787C84 (≤0.20).
6. Cruise ribbon 10–12 px tall.
7. The big bodies bend nothing at cruise: run the rev light or the prebuild's sapphire caustic tile under their bevels (RESEARCH §5 item 2a).
8. Type: Saira 500 with tabular figures for speed, 400 for values.
9. Open: the Blender studio, a logged departure for ribbon-as-tach, the empty Penpot page, join hysteresis, the upshift break-up and motion.
