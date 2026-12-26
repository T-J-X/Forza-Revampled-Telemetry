# The dash pipeline: from research to MERGED (law for every dash)

Project Lead, 2026-12-22. TJX:
- 12-22: "just sort out a perfect pipeline so we can get as much done as proper full blast"
- 12-09, still the law: "every single new dash cluster gets its own chat"; "what we could add is always going back to the penpot board if the review is not happy and tweaking things etc"

It keeps the nine steps and the loop TJX approved on 12-09 (old page: `DASH-PIPELINE-2026-12-09.md`) and changes how we get through them.

**Since 12-22, 20:08 UTC the first question of every look is TJX's film** ("keep going, make them all look like the blender renders"): steps 3 and 4 ask it before anything expensive runs. The bar, the sheet tool and the order in which the finished dashes are done again: `reviewers\film-bar\README.md`.

## 1. Why we change
| Measured on 12-22 | So |
|---|---|
| With 40 chats at work an allowance is gone in 7 hours. The fastest dash we ever made took 14. Since 12-15 no dash merged. | Few dashes at a time, each one to the end. |
| 34 dash chats shared half of the usage. The six nearest to a merge got 13%, leads and tools 40%. | The eight dashes at work get two thirds, everything that is not a dash at most one third. |
| The graphics card's line was never empty, and the card stood at 6% load: its jobs waited for memory, disk and processor. | The card's line only for work that loads the card, and fewer chats, so that it gets memory. |
| 36 of 67 boards were held once, 32 of 33 passed at the second try. 20 of 35 plates came back or lost their PASS. | Check yourself first: `PRE-CHECK.md`. |
| All six nearest dashes opened a board or a plate again that had already passed. | A PASS stays a PASS (section 5). |

## 2. The pace
- **Eight dash chats at a time,** and the shared ones they need: coordinator, Lead · Design, Asset check, OSD, Lead · TJX desk and the orchestrator whose dash is at its gate. The Tools chats, Efficiency, Tracking and the Project Lead answer when they are rung. Every chat stays on Opus at max effort (TJX, 12-22): the pace comes from the number of chats alone.
- **The first eight:** BugattiTourbillon, FaradayMandala, KoenigseggGyro, PaganiHorologerie, T50Floodlit, RattrapanteSector, AmgMbuxClassic, CarplayIsland. The next one starts at a merge, in the order of `ETA-ALL-DASHES.md`.
- **Codex builds beside us** (TJX, 12-22: "you and codex will work together on these dashes"), with its own allowance and through the same lines and gates. Who has which dash stands in `codex\BOARD.md`. Look there before you wake or start a dash.
- **A place is free** when a dash is MERGED, or when it can do nothing at all for 3 hours. Then it writes its next step in `TASK.md`, pushes, ends its turn, and Lead · Efficiency rings the next one. Nobody else rings a dash that is not one of the eight.
- **The number of dashes is the limit, not the points an hour.** A dash chat at work costs about 0.55 points an hour, a shared chat about 0.3 (measured 12-22, 13:02 to 13:48), so these chats use about 6. Above 7 for an hour Lead · Efficiency looks for a chat that works and is not on the list; a dash is never slowed down. More than eight at once would finish later: they share one graphics card. When the allowance is gone TJX presses a reset (yes of 12-22 14:24 UTC); without one, the last 10 points are for merges and panels.
- **No turn longer than 30 minutes.** A message, "stop" included, reaches a chat only between two turns. More to do? Start `sleep 20` as a background command, end the turn, and it wakes you.
- **Goal: four MERGED in each allowance.** Lead · Tracking counts it.

## 3. The nine steps
| # | Step | Done when | Gate |
|---|---|---|---|
| 1 | Research, 3 to 4 h | `RESEARCH.md`: the real display from 15+ sources; its motion from real video (start-up, shift, limiter, gear change); the real redline and cut; every material with a close-up photo; what we want to beat | orchestrator |
| 2 | Board in Penpot | the seven pictures of `PRE-CHECK.md` for each view at 4K, real photo and board side by side, limiter in the form, motion notes | R0: orchestrator, then Lead · Design |
| 3 | ComfyUI, then Blender | **first one small look test beside TJX's film, at the size the dash has on the screen** (`reviewers\film-bar\beside_film.py`; a few minutes of the card, before any final plate); then all masters at 4K, two light keys, recipe in asset-forge | **"As real as the film?" yes from Lead · Design or the Project Lead**; then Asset check, then stage 4 from Lead · Design, on the same photo sheet |
| 4 | Code, first look | everything the board draws as light or print; the plates as soon as they pass; pictures on three cars, **and the running dash at its own size beside the film** | orchestrator: yes or no on the look; Lead · Design or the Project Lead: as real as the film. **One no stops it here, before goldens, blind read and panel** |
| 5 | Verify | GitHub green on the exact head, goldens, before and after frames where needed, live bench | everything green |
| 6 | Gate R1 to R12 | every line has its log | orchestrator |
| 7 | Six-lead panel | section 5 | all six seats and the checker |
| 8 | Merge | rule 16 of `AGENTS.md`, in the order of `MERGE-ORDER.md` | coordinator |
| 9 | TJX drives it in Forza | the verdict is in `tjx-verdicts.md` and the dash's `HISTORY.md` | TJX |

- **Steps 3 and 4 run side by side:** light and print go into code while the plates render, on the four terms in `BRIEFING.md`, section 2.
- **No new board while eight boards with R0 wait for plates.** A board nobody can render yet only gets old. This does not hold for Codex's dashes, nor for the rework of a board that exists.
- **The compact layout comes after the merge** (Orchestrator · Scrim, 12-22), unless it is drawn already.
- The dash's folder holds its rules (`AGENTS.md`, `SKILLS.md`, `TASK.md`, `HISTORY.md`, `RESEARCH.md`, `ASSETS.md`, `README.md`, `HANDOVER.md`). The orchestrator brings them up to date before the chat starts.

## 4. Which machine does which work
A chat thinks, draws and writes. Everything else is handed to a machine, and the chat ends its turn. The app wakes it when the job is done.

| Work | Where |
|---|---|
| fmt, clippy, tests, dash_gates, parity, release programs | GitHub, by pushing the branch: 10 min, free |
| goldens, and main against head byte for byte | GitHub: `gh workflow run goldens.yml --ref <branch>`, 10 min, as soon as it is on `main`. Until then WSL here |
| review pictures, sequences, before and after frames | lane `light`, two at a time, beside the card's own job |
| everything in Blender and ComfyUI, look tests too | lane `local`, one job at a time (one job fills 7.2 of the card's 8.2 GB) |
| live bench and every GPU time you write down | `gpu-lock run --alone`: a time measured beside another job is too high |
| anything nobody waits for, and all final plates when the allowance runs low | the night shelf (section 7) |

- **One card job per dash in line.**
- **A stock program for looks:** Tools · Blender is putting an asset-forge with `hero-scene` into `Dash_Tools\bin`. It tries lights, materials and shapes from a scene file, without a build.
- **Shared code** (the kit, `common/`, `review.rs`, preview-export) goes in one train a day, which the coordinator puts together: one check, one push. A dash does not wait for it unless it cannot go on.
- **Runpod stays closed** (TJX, 12-22: "Nah its good"). Everything asset-forge needs is on this PC.

## 5. Decide once
- **A look test is a sheet, not a picture:** 8 to 12 numbered variants of the one thing that is open, at 1:1, with the real photo in the same sheet, in one Blender launch. Pick one, write why, go on. After three sheets for one part, ask Lead · Design with the sheets.
- **Final plates are rendered once,** when the look is fixed: all keys and views in one script.
- **A PASS stays a PASS.** After R0 or stage 4 only three things open a part again: a hardware gap against the named photo, a broken rule, or TJX's words. Every other idea goes on the list "next round" in `TASK.md`. A new general rule counts from the next board on, unless TJX says otherwise.
- **One full panel for each dash.** First the two hardware seats (`tech-artist-lead`, `hmi-design-director`) look at the final pictures beside the photo, and their gaps are fixed. Then all six seats and the checker, once. The seat that raised a hardware point says yes to its fix. No merge while a hardware or recreation gap is only reported (TJX, 12-08).
- **Every panel starts from a prepared packet** (`reviewers\panel\README.md`, one command of 20 seconds): each seat gets its own questions word for word and one page of facts, reads no rule page, and has at most 60 steps, the checker 80. A panel the old way cost 1.8 points of the weekly allowance.
- **A change to a finished dash** (limiter look, car-aware revs) gets three seats, design director, HMI/UX and Rust systems, and no separate checker; one panel for one pull request.
- **A request without its pre-check waits unread.**

## 6. When a review says no: always back to the board
"A review" is a no at any gate, a confirmed panel finding, a BACK that changes the design, or TJX's no in Forza.
1. Change the board: the parts the finding names and what they touch. Export before and after.
2. The orchestrator checks those parts against R0 and the finding.
3. New hardware or material goes through step 3 again.
4. Build again. Run again only the lines that failed and those the change can affect.
5. One line in `HISTORY.md`: the finding, board before and after, what changed after it.

Only a finding nobody can see (speed, memory, tests, lint) goes straight to code. Rework after a merge is the same loop in the dash's own chat.

## 7. The night shelf: the card works when no chat can
`pipeline-2026-12-22\night\README.md` says how: a folder with `run.cmd` and `job.json`, then `submit.cmd <folder>`. It runs jobs one after another through gpu-lock, also when the allowance is used up, needs 4 GB of free memory, and writes every result into `night\STATUS.md`.
- **When Lead · Efficiency sends "save state",** each dash with a fixed look puts its final plates there before it ends its turn.
- The Project Lead starts and stops the runner.

## 8. The chats that are not a dash
- **A row in the mailbox instead of a message,** unless the other chat cannot go on without it. Waking a chat that slept for more than an hour costs as much as ten steps of work.
- **Orchestrators** are awake only for a dash of theirs at a gate.
- **Lead · Efficiency and Lead · Tracking** let scripts write the logs, and wake for a threshold, a free place or a fault.
- **Tools chats** sleep until somebody writes. No checks of a tool that works.
- **Several commands in one step.** Every step pays for the chat's whole history again.

## 9. The numbers Lead · Tracking puts on the ship board once a day
| | On 12-22 | Goal |
|---|---|---|
| Dashes merged in an allowance | 0 | 4 |
| Points an hour | 14 to 17 | about 6 |
| Boards that pass at the first try | 46% | 80% |
| Plates that come back | 42% | 25% |
| Load on the graphics card while its line is not empty | 6% | 50% |
