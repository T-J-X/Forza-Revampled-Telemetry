# KineticLiquidMetal: task

## Now

- Stage: board
- Board v14 (2026-12-16) is on hold: orch-psychedelic asked for four fixes at 13:54 UTC that day. It has not been to Lead · Design.
- v14 also breaks the shared limiter law, as it stands on 2026-12-22, in two places: the strobe is orange-red where it has to be white, and the thread stands at .83 in cruise where .50 is the most.
- On the branch, not on `main`: code v14, not compiled since its last edits (head `10be36aa`, 2026-12-16 14:34 UTC, 54 commits ahead of `main`, 11 behind). `main` has the scaffold and the prebuild files.
- Last code that was built: v13c, 2026-12-08. At v12 the 30 tests, clippy and fmt were clean, and the card took .27 to .36 ms per state, .34 ms p99.
- The chat stopped on the Project Lead's word on 2026-12-16, so that the Bugatti went first. That hold ended on 2026-12-22 05:48 UTC. At 11:11 UTC that day there was no newer commit or post. At 11:12 orch-psychedelic wrote three more points for the board, now in item 1, for when Lead · Efficiency rings the chat.
- Needs: Penpot, then the 3070, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `10be36aa` and worked over on 2026-12-22. The old ones are in `D:\FH6\dashes\kinetic_liquid_metal\archive\pages_2026-12-21\`.

## Next action

Draw board v15 from `2026-12-16_v14_board.png` with the whole list of item 1 on it and the photo of the real mercury ring open beside it; the proof is a 960x540 glance of held shift beside held limiter, in both strobe phases, that a blind reader tells apart.

## Left, in order

### 1. Board v15 with everything on it, then one R0
Lane: Penpot, a review
Seen on v14: an even orange ring round the gear, which is a bezel again; a five-pointed star at the shift; soft grey shading where a mirror belongs; shift and limiter that differ by a drip and a few satellites; no idle and no drift state. So v15 shows, once and together:
- the metal round over its whole width, the window and the strip in it as hard-edged arcs, each twice; the window at .35 at most (v14: .94 in cruise);
- five lobes with round crests, crest R 148 and hollow R 127, turned a few degrees off 12 o'clock;
- shift: the metal lit from inside, 15 px wide under a crest and 10 px in a hollow, fading out over the rest of it; the brightest of the four pictures;
- limiter: that light out, the thread dimmed, the satellites off the crests, the drip white. v14 counts 12.5k in the build-up, 14.2k at the shift and 16.5k on the limiter, without the gear digit, and RL11 keeps the shift the brightest. The request gives the measured strobe box, under 42 px;
- the thread at .50 at most in cruise, its highlight fading both ways, its reflection in the metal's rim, and the channel with lip, wall and floor;
- idle (the oval), cruise, build-up, held shift, held limiter in both strobe phases, drift; the compact layout (1200 x 540); the Porsche logo from the car's own file, not typed as on v14, and larger, readable at 1:1;
- the crops for the open questions.
File R0 in `D:\FH6\orchestrators\reviewers\requests\`, post the board (P2), and ask the coordinator for the kit's ring section on the same day (SKILLS.md, "Gaps").
Done when: Lead · Design has written R0 PASS.
- Done: no

### 2. The room and the hardware, in one job
Lane: the 3070, a review
Seen on v13c: the drop's face is flat pale blue and yellow inside a black band, a dark collar sits round the gear, the track is a flat grey band, and the thread has a broken dark line on its inner edge and blue slivers. First the ComfyUI picture of the room, then one Blender job for the studio map and one plate with all the still hardware (SKILLS.md, "Blender plan"). Tools · Asset check gets the files in one row with the FG answers; then the plate goes to Lead · Design at 1:1.
Done when: a sheet with `02-natural-aluminium-G04351.png` of the film bar shows no part flatter, Tools · Asset check has passed the files, and Lead · Design has passed the plate at 1:1.
- Done: no

### 3. The code on the board's shape
Lane: a build slot
The names the first v14 build missed; the round section, or `PUDDLE_H` and `PUDDLE_EDGE` at 43 px until the kit has it; the cap on the star; the light of shift and limiter on `sig.limiter_held`; a white drip; the satellites at the crests; the thread in the rim.
Done when: the dash's tests, clippy and fmt are clean on a head that matches the board.
- Done: no

### 4. One render for every look question
Lane: the 3070, a review
One `preview-export` run gives the states, both sequences and the card's time. From that one folder: the cold read, orch-psychedelic's v14 list, the flash audit on held shift and held limiter, the static check, and the sheet beside its three siblings. A twelve-cylinder on the limiter is the worst case for the card; version 12 stood at .34 ms p99 against .5.
Done when: orch-psychedelic answers yes to its v14 list on a real render; nobody in the cold read says knob, cog, star or bezel; the readout "4,500 rpm" is read right to within one numeral; each state stays under .5 ms p99 on the 3070.
- Done: no

### 5. The records
Lane: none
`RESEARCH.md` still describes higher modes, a collar and a gain on the film. Bring it to v15: the mercury ring as the nearest real thing, with its law; the constants that are decided; the photos with their licences; the housing section; the compact layout; a line for each of the 41 findings of issue 112.
Done when: each finding has its line and the note matches the code.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Matrix row, `dash_gates`, live bench active and parked, goldens twice on WSL lavapipe.
Done when: the output of each is in `HANDOVER.md`.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
The panel of 2026-12-08 was on v3 and does not count.
Done when: every closing line is answered, the panel has run on the final build, each confirmed finding is fixed, and `MERGED KineticLiquidMetal` is posted.
- Done: no

## While you wait

- Rewrite `track_scene()` in the recipe: lips, walls and floor along the 240°, the flank parts in the same scene, no collar, no `front_fill`. Only the render needs the 3070.
- Write the prompt for the picture of the room, from `PLATE_PROMPT` in the `liquid_glass` recipe: one window with bars, one narrow strip, black between them.
- Go through the 41 findings in `D:\FH6\dashes\kinetic_liquid_metal\review\board\pr_comment.md` and mark each: gone with the old build, covered by item 1, or still open.
- Measure the drops with 3, 4 and 5 lobes in Fig. 8 of [Ma and Burton](https://ar5iv.labs.arxiv.org/html/1802.06136) in the browser, lobe height and radius of the round caps, and write the values into `RESEARCH.md`.
- Write the housing section and the zone table of the compact layout for `RESEARCH.md`.
- Once R0 has passed: put the ring's factor into `physics.rs` with its tests: modes 2 to 5 at .86, .95, .98 and .99 of the drop's frequency, and a four still shows 2 lobes at 900 rpm, 3 at 4,200 and 5 at 8,700.

## Open questions

- Where the well's fade ends: R 114 on v14. Proposal: R 92, because the second image of each lamp falls at R 92 to 96, and the metal is black by itself at the core. Lead · Design decides at R0 from two crops side by side; until then R 114 stands.
- How bright the window in the metal may be. An invented part has .35 at most; one that copies a named photo of the real thing may have .75 if R0 says yes (shared rules, section 8). The photo here is the mercury ring. Lead · Design decides at R0 from two crops; until then .35 stands.
- Mercury in place of galinstan in the maths, and the ring's factor: a radius of 1.52 mm instead of 2.29, each ring-down 1.65 times as long, the change from 2 to 3 lobes on a four at 2,700 rpm instead of 2,920. The ladder of 2 to 5 lobes stays. orch-psychedelic decides, because the 2.29 mm was in its go of 2026-12-16; until then 2.29 mm stands.
