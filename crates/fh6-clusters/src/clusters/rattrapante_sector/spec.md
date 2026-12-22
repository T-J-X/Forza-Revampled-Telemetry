# Rattrapante Sector (`RattrapanteSector`): brief

Copied from [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#briefs) (catalog row 36) by the code re-cut of 2026-11-28. The catalog stays the source of truth: where this copy and the catalog differ, the catalog wins, and the thread's web search comes first ([Rules for every dash](../../../../../program/phases/07-cluster-factory/CATALOG.md#rules-for-every-dash)).

- **Category:** Hypercar · **Target:** `concept` · **Kind:** new · **View:** cockpit+hood
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md), hero frames [docs/design/heroes/classic-analog/](../../../../../docs/design/heroes/classic-analog/)

**Category note.** Hypercar through watchmaking: a split-seconds chronograph movement opened up and seen working. It has no named car.

A split-seconds chronograph opened into a sector. Two long lance hands rise from a hidden pivot 640 px below the anchor and sweep a 110° fan whose chapter arc (R 880) spans the binnacle, giving about 15 px per 100 rpm. Rank 1: Saira Condensed 800 gear, cap 210, in a sapphire lens (alpha 44, 1 px rim, crescent) on X = 1920 that the hands pass behind; 15 lume batons lie on a straight chord above the arc, 30 × 760 px. Rank 2: tabular Saira Condensed 600 speed, cap 100, in the fan's right wing, which no hand reaches. Rank 3: a primary-colour main hand plus an accent hairline split hand. Idle→shift spans −55°→0°, and the top 15% of the range opens out to +20°. Rank 4: a 'shot group' of the last five shifts under the speed. Rank 5: a titanium arc rail and the Michroma name. Hood view: the same sector at R 1000 inside the 1760 × 400 envelope.

- **Signature moment:** Catch-up. On every upshift the split hand freezes at the rpm where the gear changed. The arc between it and the 12 o'clock index fills in three steps: go within ±100 rpm, caution within ±300, warning beyond. The arc's length carries the same message, so colour is never the only cue. After 1.2 s the split hand catches up to the main hand on the fast spring. It is a shift coach for a manual-gearbox driver, built from a horology complication. At the limiter only the baton chord strobes, and the main hand's lume core burns a steady shift colour. At idle both hands sit superimposed and still.
- **Telemetry:** rpm drives the main hand (needle spring with feed-forward) and the baton thresholds. A gear-increment edge, with the rpm from the frame before the drop, captures the split hand; the clutch byte confirms a real shift. Downshifts are optional: they capture the blip peak against a rev-match target from per-gear rpm/speed ratios learned live into a fixed [f32; 10] table. `Signals.shift_rpm` sets 12 o'clock (engine max rpm × the OSD's `ShiftPointPct`, tokens default 0.97; `car_profiles.json` has no shift rpm). speed drives the tabular readout. The last five shift deltas live in a fixed [f32; 5] ring buffer for the shot group. Lateral G drives the light on the rail and the hand ridges. All of these fields are already decoded.
- **References:** Split-seconds (rattrapante) chronographs; 1930s sector ('fan') speedometers and pressure gauges; Porsche 992.2 shift-at-12 rev counter; AiM/MoTeC per-gear shift thresholds
- **Phase 6 assets:** Procedural only: SDF hands, arc, batons and lens; MSDF atlases for Saira Condensed, Barlow Semi Condensed and Michroma. An optional brushed-titanium tangential map can be added for the arc rail.
- **Risk:** Hands about 900 px long sweep across the game scene and can cut through the road view. Clip them to the envelope, fade the roots behind the gear lens, keep them ≤14 px wide, and end the sector at ±55° so the tips stay inside 1440 px (1760 px on the hood). The coach must never be mistaken for the live reading: the split hand is a 2 px accent hairline with no bloom. Performance: SDF only, est. 0.12 ms.
- **Checked by pre-research (2026-11-28; where it differs from the text above, this wins):** the hood R 1000 arc is 426 px tall against a 400 px envelope (needs R ≤ 938). The cockpit tip chord is 1441.7 px, over 1440. "15 px per 100 rpm" is 10.8 on a 9,000 rpm car. 12 o'clock is stated as both 85% of the range and the shift rpm. Catch-up: keep the 1.2 s hold, then snap back on the `snap` spring (90% in 63 ms, no overshoot), not `fast`. Clutch in the automatic gearbox unconfirmed (check C logs it). The lens alpha 44 breaks optics.md (uncoated sapphire is 8.8/255). Benchmark: A. Lange & Söhne Double Split. The working is in `RESEARCH.md` in this folder, sections 4 and 9.

## The board against the brief (v4.1, R0 PASS of 2026-12-22)

Where the two differ, the board wins. The reasons are in `RESEARCH.md` and `HISTORY.md`.

- **No chord of 15 batons.** The revs light the dial's own track behind the railway scale: cream from 90% of the shift point, amber at it, the red sector on the limiter. Only the two blocks of lume in the double baton at 12 o'clock strobe.
- **Two metals, not two signal colours.** The main hand is a rose-gold lance, the split hand above it is blued steel, as on the Double Split. Gold batons stand at the thousands, a double one at the shift point.
- **The gear** has a cap of 196 (hood 158) under clear sapphire in a steel frame, with no crescent. The speed has 100 (hood 80).
- **The shift counter** is a steel disc left of the movement, not a group under the speed: early to the left of its centre, late to the right, the newest at the bottom.
- **A movement under the hands**, rendered in Blender: the split-seconds wheel with 180 teeth, the clamp's two arms and their blade springs, the column wheel, and the bridge with its ruby and blued screws.
- **Geometry.** Cockpit: pivot 640 under the anchor, rail to R 878, scale R 826 to 852. Hood: pivot 644, rail to R 844, scale R 796 to 820. Idle at −55° (hood −48.75°), the shift point at 12 o'clock, the limiter at +20°; past the shift point the scale is about ten times finer.
- **The dash's own housing** in the cockpit: black glass 12 px outside the rail with one 3 px chamfer. On the hood a black dial of its own.
- **The logo zone** under the speed holds the car's logo or the driver's name; the dash has no name of its own on it.

## Catch-up and rev lights as built (2026-12-22)

Code: `catchup.rs`, `motion.rs`, `lights.rs`; each line has its test there.

1. **The clamp holds an angle, not an rpm.** The split hand keeps the angle of the frame before the gear edge, whatever the dial does under it. The coach arc and marks are measured on the scale the shift was caught on.
2. **The shift is judged by the gear that was left:** its shift point and its cue. The shift into the top gear is scored; a shift out of a gear with no cue is not.
3. **Confirm:** the revs must reach the value predicted from the learned ratios within 15%, and fall by at least half of the predicted drop.
4. **Order of the parts.** Capture: the jaws are shut and the teeth sharp on the capture's own frame, and the column wheel takes one step. Release after 1.2 s: the jaws open one frame before the hand leaves, then the hand flies back on the `snap` spring as an offset on the moving main hand, so it lands on a climbing engine with no lag and no overshoot. A shift during the hold frees the hand first and then catches it again.
5. **Neutral between two forward gears (at most 0.5 s) counts as the shift itself.** The game may send neutral while the lever passes it; not yet seen in the real game (AGENTS.md rule 1), so the live run checks it. A stop in neutral or reverse captures nothing.
6. **Rev lights** (`lights.rs`). Only the double baton's inlay flashes, on `on_limiter`; the red sector and the sunk shift lamps key on `limiter_held`, so revs that bounce 3, 5 or 8% off the cut change nothing else. Breath and Steady key on the held look for the inlay too.
7. **The hands rest where the engine cannot be read** (Lead · Design, 2026-12-22, 15:38 and 18:21 UTC). On the limiter both hands stand at the highest point they reached while `limiter_held` is on and the foot is down. Past the shift point a drop of less than 1.2% of the limiter, foot down, is held for a tenth of a second. Tips, track and the caught shift read the same held value; a lift or an upshift frees it on its own frame. Gear and speed never rest.
8. **Print over a lamp stands dark** and comes back as the lamp fades.
