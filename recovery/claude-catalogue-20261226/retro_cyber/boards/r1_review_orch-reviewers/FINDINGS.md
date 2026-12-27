# Lead · Design R0: RetroCyber rework board R1 (2026-12-16)
Request: D:\FH6\orchestrators\reviewers\requests\20261216-0758_RetroCyber_board_r1_R0.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD on call 2 (the limiter strobe). Calls 1 and 3 are yes. Redraw 03b/03c in both views and re-check from the diff.**

- **Call 1, grammar: yes.** The A70 Panoramic Digital Meter leads as a recreation (a bowed constant-height band between the scale arc and a curved baseline, white numerals, the A70 window order, a stepped lens). TJX's golden rule: "if retro or bespoke we keep wit that". The 3C chevron arc and octagon bay go. The rewrite of the 3C lines in AGENTS.md and `sci-fi.md` (F16) changes a project rule file: send that text to the Project Lead for the edit, quoting this ruling. Do not edit AGENTS.md from the dash branch.
- **Call 2, rev limiter in the form: the form yes, the strobe no.** The red-zone arc as the cue, six 250-rpm segments thickening and lighting one per step from the shift point, the band stepping back to 60%, and the reset on a gear change are all yes; the pod row is gone. Measured here, 03b against 03c: the strobe changes 6,566 px in a **152x60 px** box (hood 7,872 px, 193x52), with **1,520 saturated red px** on the on-phase. That is over the 42 px longest side, and red on the on-phase; it is the same miss held on Gt7ModularTripod, SimInputTrace and T50. Fix: on the limiter all six segments hold **steady** hot red-orange. Only the **last segment** at the limiter end (≤42 px on its longest side) strobes, at 10 Hz (2 Hz breath in reduced flash). On, it is unfiltered phosphor white (the tube's own near-white, e.g. #E8FFF4, not red); off, it is dim-lit (never dark, F28). Keep a one-segment gap of dim between them. Post the on/off diff (box, red px on the on-phase, white px) for both views.
- **Call 3, gear colour: yes.** Amber is the A70's own ECT/TEMS phosphor, the same slanted segment set as the speed, core about 0.73 so the gear ranks first, and 10+ in two cells. The ghost "8" segments behind it stay under the static cap.
- **Condition, logo: the "TOYOTA" emblem and wordmark at the top of the hood must be the logo zone and follow the car's brand** (TJX, 2026-11-29: the logo follows the car's brand; a custom name must be able to show). Nothing fixed says Toyota when another car is driven. If the wordmark is static print, remove it, or make it the zone's Name or Both mode.
- Colour (F11, F30): yes. Yellow-green tach and side gauges, a bluer-green speed and G; the OSD key `phosphor_filter` with four choices, each keeping gear, speed and cue apart. On the amber filter, the gear turning blue-green is right.
- Static print #767676 (0.181) and the other print, digit and housing lines (F2, F4, F5, F8, F12, F23, F24, F34): yes as drawn.
- Known gaps: the lens reflection band (F18) is set in code and checked with `stretch`; the plates (P3/P4) go through Asset check and my stage 4.
- Carried to code: the ≥21-frame limiter flash audit with the one-second count, and RL17 once the host flag exists (car-aware revs: no_shift_cue/top_gear).

## R2 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, 03b against 03c: cockpit 787 px in a 29x32 box, hood 842 px in 35x28. White on the on-phase: 327 and 348 px. The 47 and 40 red px are the tip's anti-aliased edge over the static red arc and tick, not a red pulse. Segments 1–4 hold steady; segment 5 is the dim gap, and the off-phase is dim-lit, never dark (F28).
- RL4: yes. Stage against limiter-on and limiter-off differs by about 51k and 45k px in each view, and on and off differ from each other.
- Numerals lifted clear of the cue's glow: yes (3x zoom).
- Logo zone follows the car's brand, with no fixed Toyota print: yes, as reported (state 04 shows PORSCHE for 3667).
- Carried to code: the ≥21-frame limiter flash audit with the one-second count; RL17 once the host flag exists; the AGENTS.md / sci-fi.md 3C rewrite goes through the Project Lead.
