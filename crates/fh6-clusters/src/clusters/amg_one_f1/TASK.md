# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-22 (UTC)

- **A new design, v8, is being drawn.** TJX rejected v7 on 2026-12-09 ("wtf is this", "give up on this for now move onto next") and said why on 2026-12-10, in this chat: "it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on." v8 is not a tune of v6 or v7: depth and real textures at the level of the other dashes, and a creative idea of its own.
- The restart is row 12 of TJX's order queue (`D:\FH6\orchestrators\TJX-ORDER-QUEUE.md`: "AmgOneF1: new design | board to TJX first") and `D:\FH6\orchestrators\RESTART-2026-12-22.md`.
- The idea, its measurements, the four rev pictures and the departures are in `RESEARCH.md`, "v8 (2026-12-21): the revs light the room".
- Orchestrator · Hypercar looked at the first pictures on 2026-12-22 (07:35 UTC): "a strong start", with one fix, the limiter darker than the shift (done: 7% down). It answers R0 first, then Lead · Design, then TJX.
- **Where the board stands (2026-12-22, 09:20 UTC).** All 16 boards of v8 are in Penpot (nine full states, seven compact, the real screen beside them) with their live text and lines; the pictures behind them wait for the final Blender passes, which are queued on the PC's card. The scripts, their settings and what each does are in `D:\FH6\dashes\amg_one_f1\boards\v8\` (`NOTES.md`, `src\`). Next action: render, run `checks.sh` on the final passes, put the pictures into the boards, write the R0 request to `D:\FH6\orchestrators\reviewers\requests\`.
- **The wheel's shift lights are gone (Lead · Design, 2026-12-22 07:40 UTC).** "They go with v7. In the new design the screen alone carries the revs. Rim lamps return only if they sit in a real wheel rim as on ref_01 and nothing on the screen repeats them." v8 has none, so nothing changes. Source: `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`.
- `mod.rs` on this branch still draws v7, the rejected look. No visual code of v8 is written before TJX has said yes to the board.
- `origin/main` was merged at `fa324882` (2026-12-22 UTC). No cargo gate has run on that head yet. Tests, clippy and the workspace gate now run on GitHub at every push that changes code (`D:\FH6\orchestrators\BRIEFING.md`, 2026-12-22 08:21 UTC); goldens, renders and the live bench stay on the PC.

## What is left, in order

### 1. The room in Blender, look-dev
- Done when: the cruise, build-up, shift and limiter pictures read as one real lit room at 1:1 beside the real screen and the film stills (`D:\FH6\shared\references\film-bar_2026-12-21\`), and every printed label passes 2.5:1 at the blur gate, every live value 4.5:1, the gear 7:1.
- Done: no

### 2. The board in Penpot, page `07 · AmgOneF1`
- Done when: the cockpit view stands in idle, cruise, build-up, shift, limiter (both strobe phases) and drift-braking, plus the compact layout, beside the real screen, with the logo zone filled; exports are in `D:\FH6\dashes\amg_one_f1\boards\v8\`.
- Done: no

### 3. R0
- Done when: P1 is posted (a row in `D:\FH6\dashes\amg_one_f1\POSTS.md`), Orchestrator · Hypercar has answered, then Lead · Design has written R0.
- Done: no

### 4. TJX sees the board
- Done when: TJX has answered in this chat, in TJX's own words, quoted here.
- Done: no

### 5. Plates (only after 4)
- Done when: the hall, the gear cells, the light steps, the frame and one ComfyUI plate come out of `tools/asset-forge/src/recipes/amg_one_f1.rs` as 4K masters, pass Tools · Asset check A1 to A11 and Lead · Design's stage 4 at 1:1.
- Done: no

### 6. Code (only after 5)
- Done when: `mod.rs` draws v8 from the plates with the shared rev signals (`shift_rpm`, `limiter_rpm`, `on_limiter`, `limiter_held`, `no_shift_cue`), its tests, `dash_gates` and the workspace gate pass, the goldens pass twice on lavapipe in WSL, GPU p99 is under 0.5 ms and the dash's CPU share under 0.3 ms.
- Done: no

### 7. Closing review, panel, merge by rule 16
- Done when: the closing checklist and the review panel are in `HANDOVER.md` with no open hardware gap, and the Done rule holds on `origin/main`.
- Done: no

## Overtaken

The v7 plan (plates A1 to A8, code B1 to B11, boards C, order D) and the open list after the v6 panel described the wheel bar with its LED row and the flat screen. v8 has neither, so those lists are closed; they are in git at `fa324882` and summed up in `HISTORY.md`. Three lessons of theirs still bind: vet a whole plate in 1:1 tiles and not in crops; keep small printed labels at cap 18 or more; one key light for every highlight.
