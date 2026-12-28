# AmgOneF1: task

## Now

**Board on hold.** The Hypercar orchestrator owns this dash. The 22 December stop stands. The cloud review of existing sources and pictures used `codex/qualify-amg-one-f1-383fa6c9` on signed main `383fa6c9`. [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) retains the unresolved [#108 findings](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/108). No v8 board has passed R0 or received TJX’s approval.

The registered drawing still uses withdrawn v7. Forge builds the older wheel bar. Keep both out of v8. The Penpot draft predates the white shift and red limiter shown at 11:20 UTC. The [source check](SKILLS.md#v8-board-inputs) found the original photo and haze. The brake and power path is missing, and the rev light reaches past the pointer.

After an explicit restart, recover `boards/v8/src/paths.json` before exporting the live layer. Compare the hall with reference 13 at one scale. Take both layouts through Hypercar and Lead · Design R0, then show the board to TJX. Record the dated answer in [HISTORY.md](HISTORY.md). No dash code or final plates before TJX says yes. Keep the existing cold review.

## Desktop record from 22 December 2026

The branch, queue, commands and results below describe that day’s work.

- Stage: board, resting. Lead · TJX desk, 2026-12-22 15:34 UTC: stay stopped. Eight dashes work at a time; this one is in group 4 of `D:\FH6\orchestrators\ETA-ALL-DASHES.md`, and Lead · Efficiency rings it. Until then no render and no place in the card's queue. The next thing TJX sees is the board, before any code.
- The design is v8, "the revs light the room" ([RESEARCH.md](RESEARCH.md), section v8). The real screen's drawn room becomes a lit hall behind the glass; its ceiling is the tach and throws its light on the gear.
- On the branch: v8's documents, with `main` merged twice on 2026-12-22, last at `9103ff52` (`4dab5502`). `mod.rs` there still draws v7 (`37a6997c`), and the recipe still builds v6's wheel bar. `main` has only the scaffold. v7's code follows the driver's limiter style (Strobe, Breath, Steady), because a dash gate on `main` asks that of every dash; v8's code must too.
- GitHub's check on `4dab5502`, the last head with code, is green in every job (run 51096132455). A push of pages alone starts no run.
- Nine pictures are posted (`POSTS.md`, 2026-12-22): look 1 at 07:09, look 2 at 07:40, look 3 with the new frame and the compact layout at 08:10, rest, build-up and drift at 08:41, a gear numeral with a brushed face at 09:17, and at 09:55 UTC the final plates: cruise, build-up, shift and limiter (`P4_v8_final_plates.png`), the board in Penpot as a draft at 10:28, the blade tips on the limiter at 10:53, and at 11:20 a new light for shift and limiter. TJX has not answered.
- The board stands in Penpot as a draft (page `07 · AmgOneF1`, row at y 9200): nine full states, seven compact ones and the real screen beside them, all with the pictures and texts from before the red room. Digits, lines and colours are live; the pictures behind them come from "hall v8 final for the board", rendered from 09:42 to 09:50 UTC. No R0 has been asked for. How it is made: `D:\FH6\dashes\amg_one_f1\boards\v8\NOTES.md` and `src\` beside it.
- Newer than the board, and not in it yet: the light of 11:20 UTC (white room at the shift, red room on the limiter, a pointer in every state, no red in the build-up), mixed at half size only; and a scene for the next pass, previewed in part and never rendered (`hall9.py`, `house9.py`, `chisel3.py`). Everything is in `D:\FH6\dashes\amg_one_f1\boards\v8\src\`, and `NOTES.md` beside it says which file does what.
- The cold reviewer has run once on the draft, and does not run again this round. Its findings and what became of each: [RESEARCH.md](RESEARCH.md), "Cold review of the draft board".
- The final plates have smooth numerals, but the faults of look 3 are still in them (seen and measured on the posted picture): light right up to the frame, the scale constant 1.3, upright lines beside boost and dial, side blades in one long sweep, blue brackets, no shadow under the gear, a carbon strip of 22 px.
- No check has run on the light of 11:20 UTC. Before it, the flash audit said yes for the held limiter on the final plates (30 frames, only the two blade tips), and on look 1's passes for quick upshifts after two limits on the moving light ([RESEARCH.md](RESEARCH.md), "Flash in quick upshifts and on the limiter"). In the glance test every label passed but the scale's 1; its cap went from 26 to 28.5 px.
- orch-hypercar, 2026-12-22, in `mail\AmgOneF1.md`. At 06:41 UTC: carry on to a board, no dash code before TJX's yes. At 07:35: "a strong start", with one fix before the board: the limiter was brighter than the shift, so the ceiling and its light drop with the blades' latch. The chat took it at 07:39 and set it at 7%. The red room replaces that drop: red at full strength has a luminance of 0.23, so the shift stays the brightest.
- Looks 2 and 3 were measured beside reference 13 the same day. They have the depth and the idea that v7 lacked. What still differs from the real screen is in [AGENTS.md](AGENTS.md), "Who you are".
- It is row 12 of `D:\FH6\orchestrators\TJX-ORDER-QUEUE.md`: a new design, its board to TJX first. TJX stopped v7 on 2026-12-09: "give up on this for now move onto next".
- Needs: Penpot, TJX, the 3070, a build slot, WSL goldens, a panel seat.
- The pages of before 2026-12-21 are in `D:\FH6\dashes\amg_one_f1\archive\pages_2026-12-21\`.

## Next action

When Lead · Efficiency rings, compose the room again first, in outline and beside reference 13, so that the top fifth of the glass and 7.5% at each side can stay black. v8's ceiling and rev line lie inside that black now ([RESEARCH.md](RESEARCH.md), "The black border and what it moves"); the gear, the ledge and the speed move with the room.

Then correct the scene (`hall9.py` and `house9.py` in `D:\FH6\dashes\amg_one_f1\boards\v8\src\`) and queue one more pass of the hall; the last one took under 8 minutes on the card. In it: a hall that ends in the dark, so that it is whole without the housing (item 1); scale constant 1.19; nothing lit past the rev line but the red zone's dim mark; no upright lines beside boost and dial (`hall9.py` has the walls in one piece already); side blades as two straight runs with a short knee; clear brackets; a shadow under gear and brackets; a frame of 4 px with a bright and a dark side; the carbon strip 36 px high or gone. The board's live layer stands in Penpot over the plates of 09:55: change both when the pass is back. Proof: a sheet at one scale with reference 13, the plates of 09:55 and the new hall, with the five "send it back" lines of [AGENTS.md](AGENTS.md) answered in numbers.

## Left, in order

### 1. The final hall for the board, in one more pass
Lane: the 3070
Cruise, build-up, shift and limiter from one scene, written in `tools/asset-forge/src/recipes/amg_one_f1.rs` and not in a loose script. Then a yes turns into plates by raising size and samples, not by building again.
- The top fifth and 7.5% at each side stay black, as on photo 13 (reference 13). That v8 is lit up to its frame is a fault, no departure: that black is what takes the box away. TJX sees this board before any code (Lead · Design, 2026-12-22, no. 112).
- Without the housing the hall ends in the dark: the light dies before the glass does, and the floor's front edge closes the foot. So the dash is whole without the housing, and a housing, when it is switched on, stands outside that black (Lead · Design, 2026-12-22, no. 113).

Done when: the four pictures read as one real lit room at 1:1 beside reference 13 and the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\`, no "send it back" line applies, the black of no. 112 is there in each, and the shift's sum of light is above the limiter's.
- Done: no

### 2. One board round with everything in it
Lane: Penpot, a review
The board carries the look at 1:1, so that R0 and TJX judge the real picture. On it:
- idle, cruise, build-up, shift, limiter in both strobe phases, drift with braking, cruise with the housing off, a car that revs to 4,500 and one to 18,000 (RL22), and the compact layout in its 1200 x 540 box;
- reference 13 and rejected v7 at the same scale, with one line and one crop for each of the five reasons of 2026-12-10;
- the logo zone with the Porsche logo or the name TJX, readable at 1:1: on its plinth with the housing, and without it in the same place on the glass, at most 0.20. Both stand on the board that goes to TJX (Lead · Design, 2026-12-22, no. 278);
- the blur gate, measured: gear 7 to 1, live readouts 4.5 to 1, rev light 3 to 1, printed scale 2.5 to 1;
- orch-hypercar's numbers measured again, with the GPU time at 4K, which is still open, and the questions below.

Done when: the board has its P1 row in `POSTS.md`, and orch-hypercar and then Lead · Design have answered R0 with yes.
- Done: no

### 3. TJX sees the board, once
Lane: TJX
One sheet, one question. Until the answer: no dash code and no final plate.
Done when: TJX's answer is quoted in `HISTORY.md` with its date.
- Done: no

### 4. Plates
Lane: the 3070, a review
The ComfyUI haze plate first. Then the approved scene at twice its size on screen: hall, gear cells with their shadows, light steps, frame, plinth.
Done when: Tools · Asset check says PASS on A1 to A12 for every master, FG1 to FG12 are answered, and Lead · Design says yes to the plate at 1:1.
- Done: no

### 5. The new build
Lane: a build slot, the 3070
Small files instead of one `mod.rs`; the shared rev-limiter API (`shift_rpm`, `limiter_rpm`, `on_limiter`, `limiter_held`, `no_shift_cue`); the row in the telemetry matrix in the same commit; v7's code gone.
Done when: the code render matches the board in every state and shows the logo at 1:1, and a test holds the scale's shape (64% of its end at the middle of the rail, no channel lit past the line).
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Tests and `dash_gates` first. Then one booking of the card for the review set, the held limiter and the live bench (active, parked, dimmed; tell TJX first). The goldens last, when nothing visible will change any more.
Done when: the blind read, the flash audit, `dash_gates`, the live bench (under 0.5 ms of GPU, under 0.3 ms of CPU) and the workspace gate pass, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, no hardware gap is left open, and `MERGED AmgOneF1` is posted.
- Done: no

## While you wait

- Run the flash audit again on the final hall's passes, held limiter and quick upshifts: its two limits hold for one light mix only, and the red room is new.
- The R0 request is drafted in `D:\FH6\dashes\amg_one_f1\boards\v8\R0_draft.md`, with gaps for the numbers of the final hall: gear contrast, pixels that differ between shift and limiter, light sums, texture memory, GPU time. Its text on the limiter is older than the red room: write that part again.
- Add the missing motion rows to `RESEARCH.md`: start-up, and the light on the frame.
- Move the look's scene into the recipe file and commit it; ask Tools · Blender for the lens shift.
- Measure reference 13 at 4x: the pitch of the floor's dots near and far, the two lines of a bracket, the joints in the lip.
- Write the text of the row for the telemetry matrix: which part of v8 reads which field.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Is v8 the design? It can be asked only with the board of item 2 | TJX | 2026-12-10 |
| The dial shows G, which belongs to AmgMbuxTrackPace. The real dial is the traction control: may it show `slip_deg`? | orch-hypercar, on the board | 2026-12-22 |
| Ruling 112 keeps the top fifth and 7.5% at each side black. Does that hold for the compact box of 1200 x 540 too, where the hall fades over its last 40 px? | Lead · Design, with the board's R0 | 2026-12-22 |
