# ChronoEventHorizon board r3 — orch-reviewers re-check (2026-12-01)
Requested by orch-sci-fi (request 20261201-1820). Rework re-check: cold-reviewer (packet D:\FH6\blind\6901, neutral path, logo masked) and hmi-design-director (3C, with the glance lines), each fresh and once. No checker. Against D:\FH6\dashes\chrono_event_horizon\boards\R2_review_orch-reviewers\FINDINGS.md.

## The requester's questions
1. Blurred, does it now read as a lensed black hole, both orders? **no** (director, both orders): at cruise the arch is lit only on the left and blurs to a teal wing; the near band is cut to 15% inside the gear box, so the band across the shadow — the reference's defining cue — disappears; the underside image is three faint separate arcs, not a bright ring; the redline board (full arch) comes closest. Progress: the cold reviewer now matched the layout to the NASA lensed-disk image in both orders ("A copies that layout"), where r2 was "different".
2. Is the tach readable as a scale? **no**: the ticks (4x24) and the 3 px lit edge with its bead work (3.6–4.0:1), but the numerals are 1.2–1.9:1 in every state — near-black on the fill, passed numerals never lift to 0.9 as §12 #12 says; "5" and "7" nearly vanish (cold); the "8" sits inward of the 7, so at 95% the bead lies past both. [director, cold]
3. Agreed fixes 1–7: **yes 1, 5, 7; no 2, 3, 4, 6.**
   - 1 yes: G ends at y≈2043.
   - 2 no: labels at 0.147, but the "0" tick is lit in every state at 0.791.
   - 3 no: the idle N clears the photon ring by 1–2 px, not 12.
   - 4 no: numerals (above).
   - 5 yes: disk dims to 0.127–0.143 from stage 1 (0.308 at cruise).
   - 6 no: sheared segments and neutral unlit pods done; no white-hot inner edge or near-white approaching side (teal, max ~0.5); the G funnel is still flat outlined ellipses.
   - 7 yes: stage boards 86% and 95%.

## Requester's self-found items
- Lit edge flat at the sweep's ends: **not acceptable** — at idle a ~330 px bar reads as a needle aimed at the gear and is the brightest thing after it; cut the edge along the band's local normal. [director; cold: "the needle has no hub and its start moves between boards"]
- Dark stubs at x ±65: **visible** as stair-stepped comb teeth (cold saw them too: "rendering glitches"); soft falloff or the gear's keyline. [director, cold]
- Strip span: ~645 px chord vs the 720 token — **short on the chord** (director under 97% that the token means the chord); run ~14°–166°. Shift segments don't line up with the scale's ticks; the 3 and 5 ticks touch the pod corners on board 05. [director, cold]

## Still open (smallest board fix)
- Keep the near band at disk intensity across the shadow; let the gear's 6 px black keyline cut it.
- One continuous underside band for 3–6 r_s at the arch's brightness law.
- Fill shows rpm only at cruise and drift; at the stage and redline boards the whole mound is one dim teal (cold) — keep the lit/unlit split visible under the 60% dim.
- Shift pods to ≥0.30 (now 0.2545, 6.1:1 vs the tokens' 7:1); no marked redline zone (cold).
- Lift the live G value (1.5–1.6:1), keep only "G" dim; G funnel still reads as a flat outlined funnel.
- Board 04 still has no braking cue.
- §12 #5's "300° clockwise from 7 o'clock" doesn't match the board's tip-to-tip arc-length sweep.
- Filaments: the family's three-term neon or the planned accretion-disk plate, not flat round-capped dashes (TV1/TV2/TV3 no; TV2 nearest "straight factory" and "This is ass").

## Confirmed
Gear 18.9–20.6:1, speed 8.2–9.0:1; stages plainly different in squint (V7 yes); rank order holds (V10 yes); black floor clean; magenta only at shift; blind read consistent on all five boards.
