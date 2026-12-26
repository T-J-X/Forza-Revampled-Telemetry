# F35HelmetHmd: task

## Now

- Stage: plates
- On the branch, not on `main`: the research, TJX's two answers and the asset recipe. Head `5766b8a9` (2026-12-22, 10:14 UTC), level with `origin/main` and 11 commits ahead. No dash code; `mod.rs` is the scaffold there and on `main`.
- New on 2026-12-22: round 4 of the cloud tile (`2f8ea5e2`), the deck band as a cloud volume (`d046f1bc`), one scale of 18 px a degree (`73657c6e`), and the plan of board r4 (`d672eee7`; `RESEARCH.md` 11.11 to 11.13).
- What holds it up: the 3070. The fault in asset-forge's tile step, which left noise that the 4x upscale turned into shards, is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` before the next tile. One job has waited for the card since about 09:36 UTC, place 22 at 10:32: tiles `_g` to `_j`, four more looks, and a small sweep of the cloud volume.
- Passed: board r3 (Lead · Design's reviewers, 2026-12-09); the build chat checked the last two points itself on 2026-12-16.
- Sent back: cloud tile `f`, by Asset check, for its seams on 2026-12-21 and for its form on 2026-12-22.
- Found on r3 on 2026-12-22, by measuring it against the real page: the marker leaves its ladder, the bank pointer goes the wrong way, and the rung numbers do not fit the gain ([AGENTS.md](AGENTS.md), "Who you are"). All three go on board r4. The plan settles the third; the first two are still to be drawn.
- Needs: the 3070, then Penpot, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `577a91ec`. The old ones are in `D:\FH6\dashes\f35_helmet_hmd\archive\pages_2026-12-21\`.

## Next action

Answer the open rows in `D:\FH6\orchestrators\mail\F35HelmetHmd.md`; none of them needs a lane. 10:17 UTC: take the tile step out of the job that waits for the 3070, so that only its Blender part runs, and hold the older tiles against their 1024 px bases at 1:1. 09:33 and 11:47 UTC: work Lead · Design's two rulings into the plan of board r4, `RESEARCH.md` 11.13. The rev line runs on round the gear's box, and its last piece, in the middle of the lower edge, at most 42 px with its glow, is the one that flashes, not two carets and not a pair at the box (Lead · Design, 2026-12-22, no. 230; [AGENTS.md](AGENTS.md), "The rev limiter").

Merge `main` with the seam fix, push, fetch the new exe from the GitHub run and queue tiles `_g` to `_j` again. Put them on one sheet at one scale: each beside its 1024 px base at 1:1 (check A12), 2 x 2, the MODIS day photo for the form, NASA's moonlit deck of 2012-09-27 for the tone. File the best as a new row in the Asset check inbox. The 2 x 2 must show no lattice, and column 0 must differ from column 2048.

## Left, in order

### 1. A cloud tile that passes
Lane: the 3070, a review
Done when: Asset check says PASS on the tile and its name is set as `PASSED_TILE` in the recipe.
- Done: no

### 2. The deck band in Blender
Lane: the 3070, a review
The small variants of the volume run in the job that waits now. Once the tile has its PASS, one more job renders the full band of the best variant.
Done when: the 4096 x 1024 band passes Asset check, the runtime file and its row in the folder's `ASSETS.md` are committed, and no repeat shows across 4096 px.
- Done: no

### 3. Board r4, with everything Lead · Design must see
Lane: Penpot, a review
One request asks for R0 on the board, the look check on the deck band at 1:1 and the compact board. File it straight with Lead · Design and copy orch-sci-fi. It shows:
- **Places:** marker, ladder, horizon and bank arc as one group that goes sideways with the slip; the marker on the horizon and the pointer on the raised side; the marker at 20, 14 and 16 px and at 38, 27 and 31; lines cut 9 px clear; six dashes to a half rung; the ends of the bank arc twice as far out as the rungs' (r3: 0.4 times).
- **Print:** the `5` rungs at 90 px, 18 px a degree for everything; the comma and point close to their digits.
- **Light:** 3 px lines as bells beside reference 8 at 1:1, not the 6 px halo; the gear, the marker and the shift box a clear step over the rest; horizon and rungs at 0.20 or less while they stand level and still, which is most of the time until item 6 is done (r3: 0.749 and 0.52); the deck under a line at a third of it or less.
- **Revs:** the four pictures of [AGENTS.md](AGENTS.md); lit and dark limiter frames that differ only in the last piece of the line, in the middle of the box's lower edge, inside 42 px; that piece drawn as a part of its own, so that it does not read as a gap while it is dark; the box's top edge clear of the scale, which it touches on r3.
- **Views:** cockpit and hood with four states each (the hood has one); black edges round the hood's lines for daylight; the logo zone, which r3 lacks, with the Porsche logo or TJX readable at 1:1.
- **Compact:** the 1200 x 540 layout over the GT-R at 1:1 and the Subaru.

Done when: Lead · Design says yes to both views, to the deck and the light at 1:1, and to the compact board.
- Done: no

### 4. First build and direction check
Lane: a build slot, the 3070
Merge `origin/main` again first.
Done when: the scaffold is gone, `02_mid_cruise` in both views runs on live data, and the direction check is posted.
- Done: no

### 5. The rest of the dash
Lane: a build slot, the 3070
The scale and box from the shared shift and limiter signals, no shift cue in top gear, the group with its hold and dashed line, the G figure, the lap clock.
Done when: every part of board r4 is live in both views, and the tests of `RESEARCH.md` section 5 and of [SKILLS.md](SKILLS.md) pass.
- Done: no

### 6. Signs and angles from the real game
Lane: TJX
It can run beside items 1 to 5. First ask Lead · TJX desk whether a recording exists. If not, one drive of two minutes with `--capture-packets` settles it for every dash that reads these fields: a straight, a hill, a left and a right bend, a slide, hard braking.
Done when: slip, pitch, roll, heading and height are confirmed from a capture, or keep their still fallback and are named in the handover.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the shared budgets hold in both views, active and parked; the gear holds 7:1 on a bright scene in the hood; the limiter's flash audit runs over at least 21 frames; the goldens match twice.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
Done when: every closing line is answered, the panel has run, and `MERGED F35HelmetHmd` is posted.
- Done: no

### 9. The compact layout in code
Lane: a build slot, WSL goldens
Owed once the dash ships. Its board passes with r4.
Done when: the code draws the 1200 x 540 board that passed.
- Done: no

## While you wait

- Write `symbology.rs`: the group, its limits and the line cutting, with the tests listed in [SKILLS.md](SKILLS.md). It holds no `Painter`, so it may go on before the plates pass; its tests run on GitHub with the next push.
- Write the coordinates of the compact 1200 x 540 board; 11.13 has cockpit and hood. The Penpot seat is then held once, and only to draw.
- Move the measurements of 2026-12-22 from [AGENTS.md](AGENTS.md) into `RESEARCH.md` 11.2 with their pixel places, and correct its count there: six dashes to a half rung, not five.
- Make the evidence sheets for r4: r3 beside r4 at one scale, reference 8 at 1:1, reference 12 at 64 and 68 s, reference 15 at 18 s. The real page goes in as a link.
- Step reference 12 frame by frame through the roll-out (17:26:26 to 17:26:46 on its clock) and measure how far the rungs lag the marker. That gives the group's filter a real number.
- Change "infrared" to "night camera" in the recipe's comments and in `RESEARCH.md` 11.9.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the tile and a band made from it go to Asset check in one request? The tile is only ever seen through the band, but no recipe may use a tile before its PASS | Tools · Asset check | 2026-12-22, raised with these pages |

## Recovered branch checkpoint (historical, not a new approval)

The following records the original draft branch wording at `5766b8a9`. The current plan and gates above remain authoritative; verify any queued job, resource hold or claimed status before acting.

### Recovered passage 1

## State on 2026-12-16 (build chat)

- Board r3 passed orch-reviewers' re-gate (2026-12-09); the build chat re-checked SHIFT and hood G: yes (`RESEARCH.md` 11.9).
- TJX, 2026-12-16 (through the Project Lead): viewing distance "About 1 m"; green "Real yellow-green" (`#66FF4D` default, configurable). Size check at 1 m: type passes as drawn, strokes go from 4 to 3 px on board r4 (`RESEARCH.md` 11.10).
- Bespoke assets: ComfyUI night cloud-deck tile (rounds 1 and 2 rejected on the chat's own 1:1 vet, round 3 queued) and the Blender perspective deck band; board r4 adds the band and the 3 px strokes before R0.
- Draft pull request: #166.

## State on 2026-12-22 (build chat)

- Cloud deck round 4 (Asset check BACK on `_f`: A11 seam, then A4 form): new computed layout matched to NASA's MODIS photo, no seam pass (`RESEARCH.md` 11.11). Four SDXL candidates `_g` to `_j` in the recipe.
- Builds and tests run on GitHub (`D:\FH6\orchestrators\BUILDS-ON-GITHUB.md`): push, then `gh-check.sh`; the fetched `asset-forge.exe` is in `C:\fh6-targets\f35_helmet_hmd\gh\`.
- In the 3070 line since 09:31 UTC: one hold that makes the four tiles (4x upscale, masters to `D:\FH6\dashes\f35_helmet_hmd\masters\comfyui\`), four more SDXL look variants (`review\look_r4\`) and a small sweep of the volume deck. It rewrites the shared ledgers: put them back with `git checkout`.
- Next step: vet the candidates at 1:1, at 2 x 2 and beside the photo; file the best in `D:\FH6\orchestrators\asset-check\INBOX.md` with the 2 x 2 sheet; mark the two open mailbox rows done; set `PASSED_TILE` after its PASS.
- Then render the band (`--only deck_band`; `BAND_BPY` is the volume deck now), judge it against the two aircraft photos (`RESEARCH.md` 11.12) and file it too.
- Board r4: the plan is `RESEARCH.md` 11.13 (one 18 px per degree scale, the rev line that closes the gear's box, the picture behind the page's lower half). Previewed in `mockups/F35HelmetHmd/r4/` (not in git), then drawn in Penpot. Then P1 and P2 posts and R0 straight with Lead · Design, with a mail row to orch-sci-fi. Then code.

## Audit 2026-12-01
