# AmgMbuxSupersport: task

## Now

- Supercar · board v6 preparation. The cloud study covers the scale and photo checks. No new design approval or PR.
- The signed source at `7b2a3ed1` includes the original dash (`41900f12`) and car-aware revs (`fbd98eac`). The test study on `codex/qualify-amg-mbux-supersport-7b2a3ed1` leaves the running dash unchanged.
- Passed: the six-lead panel on 2026-12-01; four goldens rewritten on WSL lavapipe for the revs change. GPU 0.28 to 0.37 ms a state on 2026-12-08.
- #110 closed by consolidation into #290. Lead · Design sign-off remains open. Preserve the original findings and the 2026-12-08 re-check, including 13 of 40 points passed, 27 remaining and one regression.
- The revs change passed Lead · Design's R0 on 2026-12-22. The same day the shift and the limiter got a look of their own, on the coordinator's `claude/limiter-look` (PR 222): the ring round the gear, the rim and the gear light white at the shift; on the limiter ring and rim turn red and hold, and one white cell a side flashes. Lead · Design passed it as a board and as frames, orch-supercar's panel looked at both changes the same day, and its points are fixed (`HANDOVER.md`, "Change panel: car-aware revs"). This chat has nothing to build for it.
- TJX sent the fit back on 2026-12-15 (“fit in so badly”). The review owner is orch-supercar.
- The next gates need the Penpot source, R0, Asset check, stage 4, a live bench, repeated WSL goldens and a panel. The cloud CPU controls do not replace them.
- The December handoff calls for a recorded request to Lead · Design and Asset check before review. No request is claimed here.
- These pages were rewritten on 2026-12-21 from `origin/main` (`9cdcf267`) and measured against three photos on 2026-12-22. The old ones are in `D:\FH6\dashes\amg_mbux_supersport\archive\pages_2026-12-21\`.

## Next action

Draw board v6 P1 in the GT 63 pose at speed zero, with the fire at 4,000 rpm, shift at 7,000 and a test limiter at 7,500. Its scale ends at 8. Use the editable v5 boards on `07 · AmgMbuxSupersport` (IDs in [HANDOVER.md](HANDOVER.md)) and check the four [recovered v5 label lists](../../../../../recovery/claude-catalogue-20261226/amg_mbux_supersport/boards/v5/). The lists preserve label positions only. Use the [measured values](RESEARCH.md#scale-across-car-specs-dgm11-pre-flight) and [photo checks](AGENTS.md). Compare with `gt63_c192_supersport_idle_01.jpg` at 1:1. A 5,200 rpm control is a different state and cannot stand in for P1.

## Left, in order

### 1. Board v6, one round with everything the eye judges
Lane: Penpot, a review

Include all of the following on the full-size R0 request.

- the cockpit page in four states (rest, build-up, shift, limiter), on a low-rev and a high-rev car, as "The rev limiter" in [AGENTS.md](AGENTS.md) asks. The ring, the rim, the gear and the limiter's red band are built since 2026-12-22: draw them as they are;
- the red as on the photo, from the live shift point to the last tick. The scale then ends no more than 500 rpm past the limiter, so nobody reads spare revs there. The rev-limiter spec has this as an exception under RL15; the limiter mark stays at the limiter (Lead · Design, 2026-12-22, nos. 149 and 281);
- walls, lines, dots, ribs, numbers, rim and floor as under “Who you are”. Keep the walls no brighter than the gear. Use the supplied white pearl in `assets/logos/own/tjx_dial.png`, legible at 1:1 under [shared rule 7](../AGENTS.md).
- the rim over the 0.20 cap, with the GT 63 photo named in the request: base 0.30, highlights 0.75 through a knee. Lead · Design confirms it with the R0 of v6 (Lead · Design, 2026-12-22, no. 150);
- fixed print, labels and scale figures, at 2.5:1 at the blur gate, for F2 and F8 (today mph 2.1, M 2.2, lb ft 1.9, MODEL 1.6, x1000/min 1.5, scale figures 1.7 to 3.4). Live figures keep 4.5:1. The figures the fire has passed all stand at one level (Lead · Design, 2026-12-22, no. 151);
- the floor without lane dashes: they go, because neither the GT 63 nor the CLE 53 has them. The joints and dots of the floor carry the speed (Lead · Design, 2026-12-22, no. 152);
- hills and ground out to 720 px a side, black there, over the dead-front glass pane in the wheel delete, with orch-scrim;
- end labels 7.5, 10.5, 20.5, 24, 25.5 and 26.5 at the scale edge on both sides. Clear the rim and next number at 1:1 and pass the printed blur gate.
- the G-force page, the engine page and gear 10.

Review F1, F2, F4, F6, F8, F9, F11, F14, F19, F20 and F22.
Done when: Lead · Design passes R0 with RL4, RL7 and RL18 to RL20 yes, and the blur gate log and the sheet beside the photo are in `review\`.
- Done: no

### 2. One render: rim, floor, lip, ring and hills
Lane: the 3070, a review

One `Scene` with the rows of the Blender plan in [SKILLS.md](SKILLS.md); the same run writes the two dot masks. ComfyUI runs only if the present panorama has no ridge that takes a lit line. One row for Asset check with every file, then one stage 4.
Review F13, F16, F21, F23, F24, F26, F27 and F39.
Done when: the masters pass Asset check and stage 4 beside the photo and the film's stills, with no seam at 12 o'clock and nothing lit more than 35 degrees up.
- Done: no

### 3. Board and plates into code, on one branch
Lane: a build slot, the 3070

Use all full-size pages. The signed `RevScale` can finish 999 rpm beyond the limiter and the floor still has lane dashes. Apply only the approved R0 treatment. Also check the straight cut near y 1536, 1 px jumps at the power arc on the limiter and the colours of floor and arcs. Keep derived signals out of the telemetry matrix, which lists packet fields only.
Review F15 and F30.
Done when the full-size render matches v6 at 1:1 in all four states and the held shift and limiter differ without colour.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens

One `preview-export` run with every page and gear 10; the bench active, parked and dimmed; the flash audit on both held runs.
Review F12 and F40.
Done when: `dash_gates` passes, the GPU stays under 0.5 ms, the goldens match twice on WSL lavapipe, and Lead · Design finds no seam or lighter rectangle at 1:1 in the wheel delete, with the right arc clear of the game's centre screen.
- Done: no

### 5. Sign-off, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens

Answer the re-check's list point by point from the evidence of items 1 to 4, so that Lead · Design reads it once.
Done when Lead · Design has accepted each answer in `HANDOVER.md` and resolved the #110 entry in #290, orch-supercar’s gate and the panel have passed and `MERGED AmgMbuxSupersport` is posted.
- Done: no

### 6. Compact layout after the full-size merge

Use a separate board and R0 under [shared rule 6](../AGENTS.md). Check the 1200 × 540 box in the same four states over the GT-R and Subaru at 1:1. Minimum cap heights are 168 for gear, 84 for speed and 42 for other readings. At GT-R scale check at least 72 and 36 px for gear and speed. The Subaru previously shrank the full page to 0.71 and its small live figures reached only 4.3:1. Require 7:1 for gear and 4.5:1 for live readings.
- Done: no

## While you wait

- The signed Forge has `img::cap_highlights`. Check whether the final pass still needs dithering (F25) and account for all four prebuild files (F38) with the coordinator.
- Write the two dot masks in the recipe: rows that run to the vanishing point, pitch and dot shrinking with depth, and a test for each of the two.
- [Test study](board_v6.rs) completed for the scale end, half ticks, ribs and cap heights. Check the glyph widths on the board before any drawing code.
- [Research](RESEARCH.md) now records the V8 and CLE 53 red marks, both hot crossings, 120 rpm release and the frozen F33 inventory. Review the v6 measurements against that record.
- Six private 3× sheets compare GT 63 at 4,000 rpm with the signed 5,200 rpm control for the fire front, upper and floor crossings, rim, lip and far mesh. Match the pose and repeat at P1 before R0.
- Time the fire on the owner films of `RESEARCH.md`, "Driving frames", frame by frame: how long a press of the pedal and a rev-match blip stay lit. Put the results in the place of the guesses in the motion plan.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| How does the real display behave on its limiter? | research on owner films (`research-scout-lead`) | not recorded |
| Who owns the next editable Penpot pass? | orch-supercar | 2026-12-27 |
| Is the rim right at base 0.30 and highlights 0.75 beside the GT 63 photo (item 1)? The yes is given; the R0 confirms it | Lead · Design, in the R0 of v6 | 2026-12-22 |
