# GT3 RS Apogee (`Gt3RsApogee`): brief

- **Category:** Supercar · **Target:** `recreation` of the 992.1 Porsche 911 GT3 RS cluster (the car sold with the Manthey Kit) · **Kind:** new · **View:** cockpit
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md)

**Direction (TJX, 2026-12-15).** "do research on the most modern 2026 gt3 rs porsche the insanely fast one, the one you can get with a mantai kit thats the dash i want". The research ([RESEARCH.md](RESEARCH.md) section 12) found that car to be the 992.1 GT3 RS: no 992.2 RS has been revealed, and the Manthey Kit changes nothing in the cockpit. This brief replaces the spaceflight "Apogee" brief copied from the catalog on 2026-11-28 (the attitude ball, transfer plot and docking lights are dropped; [HISTORY.md](HISTORY.md)). The current list of work is [TASK.md](TASK.md); the board is v10.4 in `D:\FH6\dashes\gt3_rs_apogee\boards\v10_4\`.

**The cluster.** An analogue rev counter between two angled 7-inch screens:

- **Rev counter (rank 1 to 3).** A 0–10 scale with 5 at 12 o'clock, 24° per 1,000 rpm, and a Racing Yellow numeral ring with black numerals (TJX's photo 12). The ring is dim mustard at rest and lit RS yellow from 1,250 rpm up to the revs (D11). A white needle with a small hub. A digital window with a straight top edge shows the speed (60 px) over "km/h" and the gear (96 px, the hero for the manual driver, D18). "GT3 RS" in upright Titillium Web Black (D12).
- **The rev limiter is the counter's own tick track** (REV-LIMITER-SPEC; D15): print ticks dim; lit yellow from stage 1 (0.75 × shift), long lit ticks from stage 2 (0.85; the sector stays print red until stage 3), amber from stage 3 (0.93); white-hot at the shift with a red, ink-cored shift→limit sector; on the limiter the sector flashes thick white-hot ticks (on) and red-dark (off), and nothing else changes. At the shift and on the limiter the gear turns bright yellow with a bar under it (RL20, D19). The red ticks and sector come from the car's live `limiter_rpm`, never a printed 9–10.
- **Left screen.** The round 0–350 km/h speedometer with a short yellow pointer (ref 02). Inside it, the car top-down with its four tyre temperatures (each with a degree sign) and coloured bars (75 / 100 / 110 °C; unit pending check C, RESEARCH.md 12.1), in place of the real "Aerodynamics" page (the game sends no aero setting, D13). Fuel under the dial, hidden while the game holds fuel at 1.
- **Right screen.** The round G-Force page (rings at 1/2 and 1 g, the live g as a yellow dot), total g and the lap time under it ("No lap" when none runs, D14).

**Telemetry.** rpm, idle, max and limiter rpm → needle, ring sweep, tick track and limiter; gear → window gear and cue; speed → window speed and speedometer pointer; tyre temperatures → the four readouts and bars; fuel → fuel row; acceleration (felt force) → the G dot and total g; current lap → lap time.

**References.** `D:\FH6\dashes\gt3_rs_apogee\research\references\02_gt3rs_992_1_dial_aero_page_evo.jpg` (evo, the 992.1 RS) and `12_tjx_2026-12-15_gt3rs_2026_yellow_dial.png` (TJX). Every difference from the real car is a D-line in RESEARCH.md 12.1 (D11 to D23).

**Assets.** Blender (step 4): the turned dial with the Racing Yellow ring, the bezel, needle and hub, the screen glass and the pillar, through the hero library and the recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`. Each new master passes Tools · Asset check before use.
