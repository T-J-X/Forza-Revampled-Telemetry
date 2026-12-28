# LiquidGlass: task

## Now

- Stage: merged, rework
- LiquidGlass cloud builder · `codex/qualify-liquid-glass-383fa6c9` from signed `main` at `383fa6c9`. No review ref. The [private timing check](SKILLS.md#private-one-rod-studies) covers the held cut only. The live dash still draws 16 cabochons.
- On `main` since 2026-11-27 (`a40b0192`, merged with `af87bf4`). The car-aware revs (`cc80264a`) landed with `08a41d8d` on 2026-12-16: the shift is steady and only the limiter strobes.
- The car-aware revs passed Lead · Design's R0 on 2026-12-22. Its change panel is still owed and also covers the limiter's look below. This chat has nothing to build for either.
- Three shared changes to this dash's limiter, all of 2026-12-22: the driver's limiter style, Strobe, Breath or Steady (PR 177), shift lamps that go out after a lift, with a 0.5 s limiter hold (PR 183), and the limiter's own look, red with two white lights over the gear, with a paler shift colour (`claude/limiter-look-strip`, PR 231).
- Approved by Lead · Design on 2026-12-22: the 16 cabochons go and the ribbon carries the revs. The brief in `CATALOG.md` still asks for them; the coordinator edits it and the family page.
- The design sign-off board said no on 2026-12-01 with 45 confirmed findings (original issue #97, now tracked in #290). The rev-limiter spec of 2026-12-09 says no on R1, R2, R3, R6 and R10.
- Three findings have a measured cause since 2026-12-22 ([AGENTS.md](AGENTS.md), "Who you are"): the grey in the empty rod is our own hairline (F30), the even line on the capsules comes from their straight sides (F35), and the lemon is a blend of 56 px (F27).
- Fixed since: the 120 rpm release at the shift point (F37). The ghost figures in the rod were the factory dials behind it, not this dash (orch-liquid-glass, 2026-12-16 13:55).
- GPU 0.394 ms p50 and 0.461 ms p99 over the sequence, and 0.505 ms in cockpit drift braking (2026-12-01).
- Source qualification on 2026-12-27, branch `codex/qualify-liquid-glass-7b2a3ed1` from `7b2a3ed1`. All 15 scoped tests passed, including three checks of the proposed lens geometry. The one-rod board still needs R0 and #290 tracks the unresolved findings.
- The rework still needs the complete motion proof, Penpot board and R0, Asset check, hardware timing, goldens and the change and closing panels.
- These pages were rewritten on 2026-12-21 from `cc80264a` on `main`, and by the specialist on 2026-12-22. The old ones are in `D:\FH6\dashes\liquid_glass\archive\pages_2026-12-21\`.

## Next action

Check candidate F on the hood as the neck closes and opens. Of 132 moving pixels, 86 lie over the unlit lower edge of the projected rod. Check that they stay dark at shift and that the pulse reads through the glass over a white bonnet. Compare with the original R3 and the isolated insert in both palettes.

Show rest, build-up, steady shift and limiter in both views. Start with a dark rod at rest. During build-up, light runs in from both ends. The neck stays dark until the limiter, including at shift.

Capture a continuous full-dashboard pull through the last build-up, shift, limiter, bounce and release. Include the Porsche repeat, a lift, an upshift and a real top-gear cut. R3’s last frame has only the rod and its top-gear layouts still show fifth. Keep those out of the proof.

Use `visual-review render-svg` for the offline draft over `03_redline_strobe.png`. Keep the 34 px rod, 23 px visible light, clear walls and front-edge reading. Omit the hairline and cabochons. Show the brightest steady shift beside the limiter in grey at 960 × 540. Take the reviewed draft to Penpot page `07 · LiquidGlass` for the single R0 request below.

## Left, in order

### 1. One board round for everything the driver sees
Lane: Penpot, a review
One R0 request with both views, in four states each and in top gear.
- The rod grows from 22 to 34 px, on the 8 px base (Lead · Design, 2026-12-22, no. 195). Its lower edge stays where it is, so the gaps to the gear lens stay 29 px in the cockpit and 14 px on the hood; it grows into the room of the cabochon row. Two beads run in from both ends, and their front edges meet at the crown at `shift_rpm`. On the limiter only the neck is white-hot, at most 42 px.
- The drops: bowed sides, every numeral at the size it is seen, and at 0.75 g necks that leave the gear lens round.
- The gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22): the neck is that sign only where it sits right beside the gear lens, so show the glance. The beads' front edges may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55).
- The G bead at the bottom says what it shows, and the captions grow: both were not understood at a glance (the blind reader and the change panel of PR 231, 2026-12-22).
- Show rpm without the grey 0 (F2). The labels measure 2.1 to 2.3:1 and need 2.5:1. Give the rpm figure and logo each a drop or a clear anchor. Name the G lens. Draw gear 10 at cap 122 and 107. TJX’s white pearl logo (`assets/logos/own/tjx_dial.png`) must read at 1:1, including on the red palette.
- Reserve compact for its own board and R0 after the full-size merge ([shared rules](../AGENTS.md)). Of the five measured cars, the GT-R and 992 need it (orch-scrim, 2026-12-22 07:41). Check the 1200 × 540 box over the GT-R at 1:1. Keep all light inside, gear cap at least 168, speed at least 84, other figures at least 42, gear at 7:1 and speed at 4.5:1.
Done when: the board passes Lead · Design's R0 on RL1 to RL22 with each contrast written beside it, and the coordinator has the brief change for `CATALOG.md`.
- Done: no

### 2. One studio render
Lane: the 3070, a review
Every change to the light in one job, as the Blender plan says, with the `asset-forge.exe` that GitHub builds from the pushed recipe: strips that fade out, the key's core at most 6 and the ring at most 5, the far strip as the second glint, the plate faded out to 56 degrees, a soft shoulder on the liquid light (F31), and the true drops. Warn the orchestrators of OSD and VisionSpatialGlass first, because both use `studio_env.png`.
The drops stand on air: they float over black, that is this dash. The far strip becomes the second glint, with the key's length, taper and colour at about three quarters of its light. No kit change (Lead · Design, 2026-12-22, no. 196).
Done when: `studio_env.png` and `liquid_light.png` pass Asset check in one request, and our gear dome in the new light stands beside the true dome and film still `06-white-ceramic-G05692.png` at the same size with Lead · Design's yes.
- Done: no

### 3. Code in one pass
Lane: a build slot
Start from the latest verified owner-signed `main` and preserve the shared limiter changes from PRs 177 and 231 in `mod.rs`. Run the scoped tests in a build slot. [check.yml](../../../../../.github/workflows/check.yml) runs on pushes to `main` and `claude/**` only when a change falls outside `**/*.md` and `docs/**`. A `codex/**` branch needs manual dispatch for hosted checks. Verify the tested SHA and the jobs that ran.

The board in both views: no hairline, the new rod and its light, the front edges as the reading and never past the data, the beads apart until the shift point, one neck piece for each joint, bowed drops, gear 10 at its own cap, the numeral still on an upshift (F36), dim marks by light and not alpha (F28), black behind the open parts on the hood (F10), the limiter style on the neck alone. The compact layout follows its own post-merge R0.
The rim of the glass runs in small steps between the lamps today (Lead · Design, 2026-12-22 21:34, on the frames of PR 231). The lamps go; look at the new rod's rim at 3x, so that the steps do not stay. In a bounce: the power figure changes at 8.6 Hz in a deep bounce: hold it at its highest while `sig.limiter_held` (the blind reader and the change panel of PR 231, 2026-12-22).
Done when: each is in `mod.rs` with a test, and one test runs over limiters of 6,000 to 20,000 rpm (F41).
- Done: no

### 4. One run to measure and prove
Lane: the 3070, WSL goldens
Budget, renders and goldens from one build, so that no picture is older than the code.
Done when: every state of both views and the sequence p99 are under 0.5 ms with the housing panel drawn, active, parked and dimmed; the render at 0.75 g shows a round gear lens, thin necks and one rim; the blind read passes; the flash audit passes on the held shift and the held limiter; no cue shows in top gear (RL17); the hood reads over a white bonnet; and the new goldens match twice on WSL lavapipe.
- Done: no

### 5. Records and shared leftovers
Lane: none
RESEARCH.md takes the housing section, notes against the seven siblings, the reference photos, and a source for the rev form. Ask the coordinator to retire the `3_LiquidGlass` token block and `assets/liquid_glass_caustic_lens.png` (F44).
Done when: the sections are in and the coordinator has answered.
- Done: no

### 6. Closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every finding of issue 97 is answered there, the six-lead panel has run, `liquid_glass` is off `BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`, and `MERGED LiquidGlass` is posted.
- Done: no

## While you wait

- Done in [lens_study.rs](lens_study.rs). The optics and distance tests cover both views. Keep the two beads separate in the study until shift. Blending them as one makes them meet early. Check the result in pixels after R0.
- Write the recipe change of item 2 in `tools/asset-forge/src/recipes/liquid_glass.rs`: the fade in `panel_image`, the plate's own fade in the `STUDIO` script, the caps in `PANELS` and `RING_KEY`, the shoulder in `encode_light`.
- Find and measure three real photos, with links: a dome magnifier over print, a lens-front thermometer tube close up, clear drops on black glass under a strip light. Note what each enlarges, how wide its edge line is, and where its second glint lies.
- Make the evidence sheet of item 2: the glass ball of film still 06, stretched 50 times, beside 1:1 crops of today's gear dome and speed drop, with room for the new render.
- Sort F1 to F45 for issue 97 into fixed, settled by the board, by the studio or by the code, and kept with its reason.
- Write the RESEARCH.md sections of item 5.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Is the housing section (draft of 2026-12-22 05:51 UTC) right as written? | orch-liquid-glass | 2026-12-22 |
