# ZNismoSport: task

## Now

- Stage: **board R5 passed its R0** (Lead · Design, 2026-12-22 21:55, eight times yes; orch-retro 22:02 and 22:08). Layout, dial, row, pods, print, colours, shift and limiter are fixed. The findings: `D:\FH6\dashes\z_nismo_sport\boards\r5\review_lead-design\FINDINGS.md`.
- **At work since 2026-12-22 22:12 UTC, on TJX's words in orch-retro's chat: "start ZNismoSport blender round now".** Item 2 goes before item 1; the words cover the Blender round only (no merge, no deploy).
- The housing stands as one scene in `tools/asset-forge/src/recipes/z_nismo_sport/housing.rs`, on the hero library with the film's parts (branch `claude/tools-blender-film`, PR 268, merged in here). Look test 1 is in line for the card: `D:\FH6\dashes\z_nismo_sport\renders\2026-12-22_look-housing-1\`, one light to a picture, so that their balance is settled on the CPU afterwards.
- What passed is `boards\r5\v11\`, and Penpot shows it. `v13\`, made in the same hour, differs in four things: the red zone runs to the end tick at 8,500 as on `ref_02` and `ref_15` (v11 stopped it at 8), the lit grooves measure 0.48 instead of 0.51, the standard Z's white ring with a blue flare is one more light to choose, and at the shift the ring burns red in every light. Lead · Design was told by a row at 22:08; what counts is the answer to it.
- On the branch, not on `main`: the pods v5 (`d719d09a`, 2026-12-16), then v5.1 of the pods and hub on top (rendered 2026-12-16 17:58 UTC, committed 2026-12-22), the plastic grain and their recipe. `mod.rs` is still the scaffold, on the branch and on `main`; `scale.rs` (the uneven rev scale, seven tests) stands beside it for the tests only.
- v5.1 is a record, not a plate: its hub is too small, and its hoods cover the upper ticks and the 0.5 of the boost face. R5's numbers replace the recipe's.
- Light, since 2026-12-22 20:05 UTC: metal p95 at most 0.20 and never over 0.35, the ring's highlight too. The 0.75 is gone. Print stands at one constant 0.50, the screen's too.
- Needs: its turn on the 3070, then a build slot, goldens, a panel seat.

## Next action

Item 2. When look test 1 has rendered: settle the light, lay it beside photos 01, 02 and 15 and beside the film (`beside_film.py`), then one row each in `mail\lead-design.md` and `mail\orch-retro.md`. The full plate round follows on Lead · Design's yes. While the card is busy: item 1, the picture v14.

## Left, in order

### 1. Board picture v14, with Lead · Design's points
Lane: none, then Penpot
In `D:\FH6\dashes\z_nismo_sport\boards\r5\`: `NOTES.md` says what each file does. `rerun.sh V OPT V/check` renders and checks everything in two minutes, `logos.sh` and `review_set.py` add what a review needs, `full_run.sh` paints the housing first, `pen_layers.py` and `pen_pictures.py` cut the layers for Penpot, `serve.mjs` hands them to the tab.
- Draw it in mph, the setting TJX drives with. The pods follow the same setting: BOOST then prints psi with -15, -10, 0, 10 and 20, as the US screen does in `ref_19`, POWER hp.
- The pods run out on strong cars: POWER ends at 400 kW (536 hp), BOOST and G at 1.5. Same face with doubled figures, chosen from the car's own values at a car change and never under way (ruling 181, HakosukaS20).
- The housing is far too light. On `ref_02` the walls beside the screen measure 0.0003 to 0.001 and only a thin line of metal shines; the board's walls have 0.035 to 0.063, their lower corners 0.18, the dash top between the pods an even 0.12. Wanted: black leather with one sheen that dies away, walls black down into the corners, one thin bright line along the metal edge.
- A name whose letters would be under 8 px high in the centre (BAC's full name: 5) takes the maker's short mark or emblem.
- From orch-retro's second look at v13 (2026-12-22 22:08):
  - Red past the limiter needs Lead · Design's exception to RL15. Asked for on HakosukaS20's terms: full light from the shift to `limiter_rpm`, a weaker spill from there to the end tick, so that the scale marks the limiter again. Draw it so unless the answer says otherwise.
  - **Gear 10 does not fit.** Its figures are 129 px wide at 88 px high, the box has 96, and the shift row starts 76 px from the gear's middle; the narrowest cut of the font still needs 103. Find its size or place, and draw a picture of it.
  - In cruise the rev needle reads 2.2:1 at the glance and the lit grooves 2.0:1. Lift the live reading to 3:1, with 0.50 as the cap.
  - The pods' needles read 1.6 to 2.3:1. Whether small gauges need 3:1 is asked of Lead · Design, for HakosukaS20 too.
- Then bring Penpot up to v14.

Done when: `rerun.sh` says yes on v14 in mph, with zones for the rev needle and the grooves and with a picture in gear 10, the walls measure under 0.005, Lead · Design has seen the red zone and the housing, and Penpot shows the same picture.
- Done: no

### 2. Plates, all in one render session
Lane: the 3070, a review
The table in [SKILLS.md](SKILLS.md), from the dash top to the flare; R5's painted housing (`zn_hw_r5.py`) is the pattern for shape and place, `ref_02` for how black it is (item 1), the film for light and depth. The light that the ring throws on the metal is a plate of its own, because it moves with the revs. Proofs beside the photos and the film first (`beside_film.py`), then one Asset check and one look by Lead · Design for all of them.
Done when: Asset check has passed every new key, and Lead · Design has said yes to the pods beside reference 01 and to the screen beside reference 15 and the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`, with no part that reads flatter.
- Done: no

### 3. Build, then the direction check
Lane: a build slot, the 3070, a review
The modules written while waiting go together in `mod.rs`: the dash's own angle function for the uneven rev scale, the logo in the centre and the name at the "nismo" place (the shared zone's Brand, Name and Both), still parts drawn for `common::face_light`, the tyre temperature checked in the game or its fallback used, and the colour options for pod needle, face and lamp under the dash's own keys. Its row in `crates/fh6-clusters/src/binnacle.rs` is `cased`, with the housing's outline: TJX, 2026-12-22, wants every dash to stand on something where the car's own display is only dimmed, and this one brings its own housing. The code for the screen may start before the plates are in (Lead · Design, 2026-12-22).
Done when: `mod.rs` has no `Scaffold::new`, the dash tests assert the values of RESEARCH section 4, the options are listed in `spec.md` and `mod.rs`, the cruise render matches board R5, and orch-retro has said yes to the look.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: `dash_gates` passes, the flash audit passes on a held limiter, a low-rev and a high-rev car are rendered, GPU is under 0.5 ms, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
- The recipe uses the film's parts of the hero library, so `claude/tools-blender-film` (PR 268) has to be on `main` before this dash can merge.
- Before `ready`: this branch still carries orch-retro's old batch (up to `10b28616`) with 37 files of other Retro dashes. Do not delete them here and merge this branch. Tried out on 2026-12-22: Git then puts the README, RESEARCH and spec of the other branches from that batch back to old text, and shows no conflict. Make a new branch from `origin/main` instead, bring over only this dash's paths (`git checkout claude/dash-z-nismo-sport-98858e -- <path>`) and open its pull request.
- After every merge of `origin/main`: `RESEARCH.md` still has its section 11. If not, another Retro branch was merged the wrong way, and `git checkout 943f76d4 -- <path>` brings this dash's README, RESEARCH and spec back.

Done when: every closing line is answered, orch-retro has run the six-lead panel, each confirmed finding is fixed, and `MERGED ZNismoSport` is posted.
- Done: no

## While you wait

- Write `row.rs` and its tests: the four pairs, the whole row red on the frame of the needle at noon, the release 120 rpm under, nothing red with `no_shift_cue`.
- Write `needles.rs` and its tests at 60, 120 and 144 Hz: no overshoot, the stepper's top speed, the G pod held at its end stops, 14.7 psi = 1.01 on the boost face, power that never divides by zero.
- Write the recipe for all the plates on the hero library, up to the render call. It needs no lane until it renders.
- Cut the evidence sheets on the CPU: references 01, 12 and 15 and frames 45, 165 and 265 of `ref_19`, each at the size its part has on the board.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the red zone run past the limiter to the end tick, full up to `limiter_rpm` and weaker past it (RL15)? | Lead · Design, asked by orch-retro | 2026-12-22 |
| Do the needles of small gauges need 3:1 at the glance? | Lead · Design, asked by orch-retro | 2026-12-22 |

The eight questions of R5 are answered in the findings file.
