# PaganiHorologerie: task

## Now

- Stage: code and verify. Board v4.5 has Lead · Design's yes (01:23 UTC, 2026-12-23): finished with and without the outside frame, and the dash draws no ground of its own. Plate v8 and its sprites have Asset check's PASS (00:55)
- Plate v8 is as real as TJX's film render at the dash's own size: yes from Lead · Design (22:59 UTC) and the Project Lead (23:09 UTC), 2026-12-22. The last pass has the lower light from the left, a gleam on the right shoulder, room for the glints, and a small render of the screen with its own edge for the dash without its outside frame (`2f653178`). Asset check passed all 21 files at 00:55 UTC, 2026-12-23.
- Plate v7.13 passed Asset check and stage 4 on 2026-12-22 and was taken back the same evening (20:06 UTC): beside TJX's film render its metal is one even light grey sheet, median 0.119 against 0.034 (`D:\FH6\orchestrators\reviewers\film-bar\README.md`). Its shapes, parts, colours, lettering and layout stay passed, and so does board v4.4 with its shift and limiter.
- Lead · Design's answers stand in [AGENTS.md](AGENTS.md): the band stays red at the limiter, the red figure stays as dark at rest as it is, the gilt wheel stays.
- Needs: the 3070, a build slot, the goldens on GitHub, a panel seat.

## Next action

Saved at 01:45 UTC, 2026-12-23, because the week's allowance is nearly used (Lead · Efficiency). Go on here when it is back:

1. **The start-up film decides two movements** ([film](https://www.youtube.com/watch?v=cdRl8yJBVQY); RESEARCH.md, "The start-up film"). (a) Measure the speedometer's wheel in the same film, or in https://www.youtube.com/watch?v=C4Ce844EHbc, the way the rev counter's was (`review\film_start_up\measure.js`). (b) `porthole.rs`: `TACH_RATIO` becomes -1 (against the hand, degree for degree), the speed wheel as measured; the module's text, the test `each_wheel_turns_at_its_hand_angle_times_its_ratio`, SKILLS.md. (c) `needles.rs`: the sweep takes 1.0 s each way, an even 270 degrees a second. Two seconds are long at a race start: let it end as soon as the car drives, so that no hand shows a false value then. (d) One row to Lead · Design with the film's link.
2. **The two dials without the outside frame are rendered** (02:41 UTC, 2026-12-23): `dial_rev_alone` and `dial_speed_alone`, 3 keys each, 6 files; saved, not yet looked at and not used by the code. Gate, a look at 1:1, a row to Asset check; then one picture of them beside the film (`beside_film.py`) to Lead · Design; `draw_unhoused` draws them in place of the plate's cut-outs; the frameless boards on Penpot get their final pictures.
3. This dash's row in `crates/fh6-clusters/src/binnacle.rs` comes with the new goldens: `BlackOled` both ways, `Case(polygon)` with the frame and `pane((-655, -288, 655, 213))` without it, `least_scale` 1.00 (yes from Orchestrator · Scrim, 01:30 UTC), with the lists in its tests.

GitHub's check of `54143e53` is all green (run [51219325773](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51219325773)).

Two shared changes have to be on `main` before the final build, because both change this dash's pictures: TJX's own logo in the review renders (PR 281) and `Figures::Set` (PR 277), with which the speed stands by its ink (asked for by Lead · Design on 2026-12-23: 119 and 214 fall apart into single digits). Then `main` is merged in, the release build made, the whole review set drawn (section 4), the goldens on GitHub, and with them this dash's row in `crates/fh6-clusters/src/binnacle.rs`.

## Left, in order

### 1. Board v4.5
Lane: Penpot, a review
Board v4.4 (passed) shows the needle, the porthole and the red end as on the car, and the car's own screen, in ten states. v4.5 is the same board on plate v8, with a hand whose white end has two sides and a ridge instead of one flat white (yes from Lead · Design, 2026-12-22 22:59; in the code), TJX's own logo, and the dash both with and without its outside frame (TJX, 2026-12-22 22:05: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"). The compact board comes after the merge (section 7).
Done when: the ten states are on Penpot page 07; no hand is dimmer than its dial's figures at the glance; the four lines of `reviewers\dimmed\README.md` are yes; Lead · Design says yes to the ground and to the dash without its frame.
- Done: 2026-12-23, 01:23 UTC (`boards\v4.5\review_lead-design\FINDINGS.md`). The frameless pictures are drawn once more when the two dials have their own render.

### 2. Plate v8: the metal of v7.13 in the film's light, with all its sprites, in one job
Lane: the 3070, a review
The photo decides shape, parts, colours and layout; the film decides light, exposure and depth. No lift after the render; light that changes across every large face; dials deep enough for the collar's shadow; a ridged baton in place of a flat one. The four shared ledgers stay out of the commit.
Done when: at its own size beside the film render the plate is as real, yes or no, with the sheet of `beside_film.py` posted; Asset check says PASS on the plate and every sprite; Lead · Design says yes at stage 4.
- Done: 2026-12-23, 00:55 UTC, for the plate, every sprite and the screen without the frame (`2f653178`, Check 9). Open: the two dials without the frame.

### 3. The code, in one build
Lane: a build slot, the 3070
Written: the fork and its lit blade with their shadows, the rest of the rev hand on the limiter, `no_shift_cue`, the lines round the gear, the speed in figures, the bars, the measured scales with mph as the default, the car's porthole, the screen's type and colours, the limiter style, Face light, the sweep, the red end as print, `limiter_held` for everything but the tip, with tests at 3, 5 and 8% bounces at 8 Hz. The metal of plate v8 lies under the night level as rendered, so Face light moves the print alone; the grounds in `the_lights_give_the_boards_picture` are plate v8's. The Housing row takes the outside frame away.
Done when: the render matches the board in every state; every test passes on GitHub on the head; in top gear the shift look stays off and the limiter still shows.
- Done: no

### 4. Verify on one set of renders
Lane: the 3070, a build slot, the goldens on GitHub
One `preview-export` of the head feeds every check: the squint, the flash audit, `static`, the photo sheet and a new blind read. On v6.1 the blind read (seed 2216) got the gear right on 14 of 14 frames.
Done when: no hand is dimmer than its dial's figures; the flash audit on `held_sequence` frames 45 to 71 finds only the tip's strobe; the blind read, `dash_gates`, the live bench and the workspace gate pass on the head; and GitHub's golden run on the same head is green.
- Done: no

### 5. Handover and hardware gate round 3
Lane: a review
The ten items of gate round 2 are answered in the same file. The dimmed GPU line is written as NOT ASSESSED with its reason.
Done when: orch-hypercar's gate says yes on all twelve lines.
- Done: no

### 6. Panel and merge
Lane: a panel seat, a build slot
Done when: orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, no hardware gap is left open, and `MERGED PaganiHorologerie` is posted.
- Done: no

### 7. After the merge: the compact board and the housing
Lane: Penpot, a review
The 1200 x 540 compact board follows from the same numbers and shows Outfit, as Lead · Design asked; no dash waits for it.
Done when: the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

## While you wait

- **The evidence:** the ten gate answers and IM1 to IM12 in `HANDOVER.md`.

## Next round

Ideas that hold no merge:
- a button and lobe at the car's full size, if the cockpit envelope grows (they are 0.71 of it now);
- from the plan for a modern look (`D:\FH6\orchestrators\reviewers\modern\dashes\pagani_horologerie.md`, 2026-12-23): the speed 54 px high in place of 42, the screen set 6 px deep with one weak reflection of glass, the glow behind the gear as the light on a drum.

## Open questions

None. The four that stood here were answered on 2026-12-22 (see "Now"); the mph face stays ours, because no photo of a US car shows a readable numeral.
