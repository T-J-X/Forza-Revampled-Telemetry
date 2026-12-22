# Rules for every dash

For the chat that builds, reworks or reviews a dash. Read this page after the root [AGENTS.md](../../../../AGENTS.md) and before the dash's own folder. It holds what is true of all 74 dashes; a dash's own files hold only what is true of that dash (TJX, 2026-12-21: "yes i want this project organised, remove all uneccesasry stuff, and create always new agents, skills, task.md for each cluster finding new motion / blender skiss if needed").

Short names: **rule 1 to 18** are the global directives of the root AGENTS.md. **CLUSTER_PROMPT** is [the build prompt](../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md). **DESIGN_BAR** is [docs/DESIGN_BAR.md](../../../../docs/DESIGN_BAR.md). `orchestrators\` is `D:\FH6\orchestrators\`.

## 1. How the files work

**Read in this order.** After your conversation is compacted, read 1 and 2 again.
1. [ONBOARDING.md](../../../../ONBOARDING.md) and the root AGENTS.md, then this page;
2. your dash's `AGENTS.md`, `SKILLS.md` and `TASK.md`, and the last entries of its `HISTORY.md`;
3. its `RESEARCH.md` and `spec.md`, its family spec in [docs/design/families/](../../../../docs/design/families/), its category's page in [categories/](../../../../program/phases/07-cluster-factory/categories/) where there is one, DESIGN_BAR and CLUSTER_PROMPT;
4. the skills for the step you are on.

**When two texts differ:** TJX's newest words win, then the newer dated ruling (on this page, in `orchestrators\BRIEFING.md` or in your mailbox). Only TJX changes a global directive. Between undated texts the order is root AGENTS.md, CLUSTER_PROMPT, this page, your dash's files. Tell your orchestrator, so that the older text is corrected.

| File in your folder | Holds | Changes |
|---|---|---|
| `AGENTS.md` | the dash, settled decisions, TJX's words on it, its rev limiter, what must be recognisable, Never, where things are, what done means | when a decision changes |
| `SKILLS.md` | skills by step where special, the Blender plan, the motion plan, reuse, commands, gaps | when a part or a movement is added, built or dropped |
| `TASK.md` | stage, branch, PR, now, the lanes it needs, one next action, what is left with "Done when", open questions | at every step, and before you stop |
| `HISTORY.md` | what was done, decided and found, with its date, commit and file, and every word of TJX's | append only: a wrong entry is corrected by a new one |

- Your dash's chat keeps the four files current, in the same commit as the work. Until the dash has a chat, its orchestrator does. Write them as a specialist with 39 years in exactly that instrument. TJX, 2026-12-22: "remember file structure is always key agents.md, skills.md, tasks.md for each properly with 39 years experience for that one".
- Do not copy a rule from this page into them. Old `HISTORY.md` entries still name the closed cloud lane: they are history, not orders.
- A rule for every dash, or a lesson about a skill, a tool or a shared file, is one row in `orchestrators\SKILL-AGENTS-UPDATES.md`. Orchestrator · GitHub & docs lands it.
- You edit only what CLUSTER_PROMPT lists as yours. Shared code (`common/`, the kit, `catalog.rs`, the tools) is a request to the coordinator. If you are asked to make the change, it goes on its own branch, on the head the coordinator names, never on your dash's. Never edit `CATALOG.md`, and never commit the shared ledgers (`assets/ASSETS.md`, `assets.json`, `contact-sheet.html`, `forge.lock.json`).

## 2. The bar

- TJX, 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- **Film-grade hardware.** TJX, 2026-12-21, on the Tourbillon film: "the dashes looked so much more realistic than what we did or atleast the bugatti". Put every plate beside the film's stills in `D:\FH6\shared\references\film-bar_2026-12-21\`. The method is [film-grade-hardware](../../../../.claude/skills/film-grade-hardware/SKILL.md), lines FG1 and up.
- What TJX sent back on BugattiTourbillon on 2026-12-16 was materials, edges and depth: "it looks like it misses alot of materials also", then "its close but as you see bevels ,issing, inside bevels, depth and complexcity, accuracy".
- **No merge with a reported hardware gap.** Asked if a dash may merge with its hardware gaps only reported, TJX said on 2026-12-08: "New hardware images we want best of the best". A confirmed gap in hardware or recreation is fixed and checked again, never only reported.
- Every cluster shows at least one bespoke ComfyUI asset and one bespoke Blender asset (CLUSTER_PROMPT, "Asset rules"), never procedural drawing only. TJX, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar". There is no exception, and no texture for its own sake: the ComfyUI asset may be the panorama that the dash's own glass, film or metal mirrors (Lead · Design, 2026-12-22).
- Before Penpot, inspect the five golden dashes and your `references\`, and walk `kit-and-prebuild-reuse-gate` (DESIGN_BAR section 1). Sections 2 to 5 there hold the MBUX rule, the Retro rule, the behaviour rule and the known failure modes.
- Every figure on a board or the screen names its packet field in [the telemetry matrix](../../../../docs/TELEMETRY_USAGE_MATRIX.md), or it is not drawn. The game sends no oil or coolant temperature, and no gearbox, drive or hybrid mode. Where the real car has a part the game cannot drive, draw an idea of your own that it can drive.
- A material or form that departs from the approved board needs its reference or Lead · Design's yes before you make it, not after (Lead · Design, 2026-12-16).
- Before a review, read [TJX's verdicts](../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md). Answer yes, no or NOT ASSESSED, with evidence (rule 12). Write only numbers you measured, with their log: the gate measures them again.

## 3. Steps, gates and PNG posts

| Step of CLUSTER_PROMPT | Gate | Who answers | PNG post |
|---|---|---|---|
| 1. Research | the real display from several angles, its motion timed from video, its rev device, its materials, a frozen feature list | `research-scout-lead`, then your orchestrator | none of its own; the 20-minute picture below |
| 2. Penpot board | R0: every view the dash ships in, 4 states each, the real display beside the board, the rev limiter in the form, the logo zone filled | your orchestrator, then Lead · Design | P1 the board at 1:1, before you ask for R0; P2 new beside old, after each round of fixes |
| 3. ComfyUI | A1 to A12 on every master | Tools · Asset check | P3 a contact sheet and a 1:1 crop |
| 4. Blender | A1 to A12, then the look check on the plate at 1:1 ("stage 4") | Tools · Asset check, then Lead · Design | P4 the hero render and a 1:1 crop; P5 before and after, each round of fixes |
| 5. First build | the direction check | you, then your orchestrator on the look | P6 the 4K render with its review verdict |
| 6, 7. Build, verify | `dash_gates`, goldens twice, the live bench (tell TJX first), a low-rev car, a high-rev car, an EV | the commands' own output | P6 |
| 8 to 10. Page, handover, closing review | every line of the closing checklist, answered in `HANDOVER.md` | you | P6 |
| Orchestrator's gate | R1 to R12 (`orchestrators\ORCHESTRATOR-AGENTS.md`) | your orchestrator | P5, each round of fixes |
| Six-lead panel | six seats at once, then the checker | your orchestrator runs it, one panel at a time on the PC | P5, each round of fixes |
| Merge | rule 16 (section 12) | you | none |
| In the game | the dash in Forza | TJX, whose words go into `HISTORY.md` and TJX's verdicts | none |

- **A post** is a PNG sent with SendUserFile, status "proactive", in your own chat, with a one-line caption: the stage, what changed, the verdict. Then add the row `| UTC | P# | PNG path | caption |` to `D:\FH6\dashes\<snake_name>\POSTS.md`: without it Lead · Design and Asset check take no request. While you work, post a picture at least every 20 minutes. TJX, 2026-12-16: "im sick to death of one thing, each dash should regular post a png, before a penpot signoff, after it has ben with fixes, comfy ui and blender and then if needed fixes".
- **A1 to A12 in short:** A1 not blank. A2 reads as its material at 1:1 and at 960x540. A3 the detail you asked for is visible. A4 matches the board, and a real photo of the part and of each material beside it at 1:1; on a recreation the real part beats a passed board, unless the difference is logged as deliberate. A5 tiles. A6 no fringes. A7 light from the dash's studio. A8 a ComfyUI master of 4096 px, a Blender master at least 2x its size on screen. A9 recipe and seed in the dash's `ASSETS.md`. A10 the brightness caps of section 8. A11 no procedural tells: repeated straight shapes, stripes, grids, the look of another material (TJX, 2026-12-09: "never let this happen again"). A12 the 1024 px ComfyUI base lies beside the master at 1:1 and shows the same picture: until 2026-12-22 our seam step left noise that the upscaler turned into shards, so every tile and panorama since 2026-11-27 is made again. BACK means redo it: never use the master, and never hide it under code. Your request row carries your own answers to FG1 to FG12 and the path of the FG1 sheet; a row without them waits (Tools · Asset check, 2026-12-22).
- **Check yourself before you ask** (2026-12-22): the fourteen questions of `D:\FH6\orchestrators\PRE-CHECK.md`. A request without their printed output waits unread. Most of them are one command. For a board: `python D:\FH6\orchestrators\tools\preflight\check.py board --shift <png> --on <png> --off <png>` compares the strobe, the light and the red of the three frames. `check.py plate <png ...>` reads the brightness caps, clipped highlights and flat faces of each light key, `check.py tile <png ...>` the seam and repeats. It takes seconds and no lane. Put its output in the request. A no means: look there at 1:1; on old requests it stopped every held board, and also a third of the passed ones. Most of the plates that came back since 2026-12-15 had a fault it can see.
- **The board is finished before any code.** TJX, 2026-12-09: "so much in pen pot could have been refined"; asked which boards: "All always". After any no, the fix starts on the board (CLUSTER_PROMPT, "The review loop"); only a finding with no visible change goes straight to code. When Lead · Design holds a board over its materials, the next version shows the plate renders at 1:1 beside the real reference.
- **Drawing code before stage 4: only this much** (Project Lead, 2026-12-22). Telemetry code, limiter logic, tests and recipes may always go on. Some drawing code may start before the plates pass stage 4, on four terms: (1) the board has its R0 PASS from Lead · Design; (2) only parts that the board draws as light or print and that touch no plate: numerals, ticks, lit needles, lamps, limiter, motion. A part out of Blender waits, and so does every glow or shadow that falls on a plate; (3) sizes and positions come from the board's tokens; (4) no look check, P6, goldens or panel before the plates pass. It is for dashes whose next plate job is already in line, in this or the next row of `D:\FH6\orchestrators\ETA-ALL-DASHES.md`.
- **Blocked is not idle.** TJX, 2026-12-09: "well yeah whilst waiting they could be refining so much". Do the next piece that does not need the blocked tool, and note it in `HISTORY.md`. Route work round a block through chats that already exist (TJX, 2026-12-15: "Force it or you do it", then "I shouldn't have to ask"). Never go round the app's own guards or a permission check. Only a decision that is TJX's goes to TJX.
- **One chat per dash,** "Build <Name> dash", from research to merge, started by its category orchestrator and never archived. TJX, 2026-12-16: "when this project ends i want to see in finished dashes 70+ unique chats of each dash".

## 4. The rev limiter in five lines

TJX's golden rule, 2026-12-09, wins over every line below: "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better."

1. **It is the dash's own form.** Take the device from the reference and make it better. If the real display shows no revs, take the cue from something it does have (RL1 to RL3, RL21). **The test for a row** of lamps, pods, caps, tips or dashes (Lead · Design, 2026-12-22): it stays only if a photo of the real thing shows it in that place, and the real thing shows its revs in as many places as the dash. Where there is no real thing, it stays only if the form breaks when you take the row away at idle and no other part shows the revs. Every other row goes, and its stages move into the form.
2. **Four pictures: rest, build-up, shift, limiter.** The shift is steady and the brightest. Shift and limiter differ at 960x540 and without colour; check it again after every change to either (RL4 to RL7, RL11, RL12, RL19). **The shift colour is the dash family's own, never the car brand's** (Lead · Design, 2026-12-22): 18 of the 37 brands flash white or red, which reads as the limiter or an alarm. From your next board on, take it with `Palette::with_family_shift()`, not with `with_distinct_shift`, which may pick white. A dash that copies real hardware keeps the colour in its photo.
3. **Only the limiter strobes, in one piece or two mirrored ones** (Lead · Design, 2026-12-22). Each is at most 42 px on its longest side, glow included. It sits where the fill ends, at the gear or at the limiter mark, and stays dark until the limiter, also at the shift. Lit, it is white-hot at 4.5:1 or more, never red and never the shift's colour; a one-colour display uses its brightest level. It runs at 10 Hz, lit on the first frame, or as a 2 Hz breath with reduced flash. This piece reads `limiter_light_on(limiter_style)`. Everything else that changes on the limiter reads `limiter_held`, which the kit holds for 0.5 s after the last limiter frame and ends at once on a gear change or when the revs fall more than 10% under the limiter: write no timer of your own. The shift look also reads `shift_look_holds()`, and light that shows the revs reads `light_rpm()`, so an engine that bounces off its limiter makes nothing else flicker ([kit guide](../../../../docs/kit/README.md), section 11; RL10, RL13, RL14).
4. **It reads the live car:** the `Signals` values `shift_rpm`, `limiter_rpm`, `on_limiter` and `no_shift_cue`, never a constant of your own. The red zone runs from shift to limiter. With `no_shift_cue` set (the top gear, or a car whose profile says so) there is no build-up, no shift look and no gear pulse; the limiter still shows (RL8 to RL10, RL15 to RL17).
5. **It rests dark and lands on the gear.** At idle and in cruise every rev part is at most 0.20, apart from a part on the brighter terms of section 8 and the live reading itself (the fill, needle or head). The live reading may go to 0.50 there, and to full only from the shift zone on. The fill ends at the gear, meets on it or wraps it, and the gear shows a steady cue at the shift, never a pulse beside the strobe. The review set holds a held shift, a held limiter, a low-rpm car and a high-rpm car (RL18, RL20, RL22).

Answer each line RL1 to RL22 yes, or NOT ASSESSED with its reason. A no is fixed, or Lead · Design grants the exception for your dash; it is never silent. Full text, with its dated notes: section 4 of `orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`. The closing checklist of CLUSTER_PROMPT asks them as lines 46 to 67.

## 5. Motion

- Design it with [instrument-motion](../../../../.claude/skills/instrument-motion/SKILL.md), lines IM1 and up. Every movement has a row in the motion plan of your `SKILLS.md`.
- Live values move on the kit's springs from the tokens. Digits are held by `fh6_kit::Hysteresis` on the raw value. Shift, limiter and warnings switch on the exact frame, with no spring.
- A lamp, glow or level that fades lands exactly on its target (snap within 1e-4). Test it at 60, 120 and 144 Hz.
- Hardware that always turns, such as a gear train, counts as static for the brightness caps (Lead · Design, 2026-12-16).
- The budgets of rule 7 hold in every view, and parked and dimmed too: under 0.3 ms of CPU for the dash and under 0.5 ms of GPU at 4K.

## 6. Cockpit, scrim and fit

- TJX drives in the cockpit view with no steering wheel, 2026-12-16: "see i ride in cockpit no steering wheel, i dont wanna see oem but our beatiful clustersw". Judge boards, renders and fits in that view. The factory dials are always covered, also on a car that has no fit yet.
- Each dash has its own scrim or housing and its own fit. TJX, 2026-12-16: "yes each scrim and dash fit is custom for each dash we make".
- The finish follows the object (Lead · Design, 2026-12-16): a HUD is a frameless pane, an OEM cluster keeps its own finish, a wheel face gets its own carbon, a screen gets black glass. A dash with no case of its own stands on a black glass panel that Orchestrator · Scrim & dash fit builds; the glass encloses every mark the dash draws, with 12 px to spare (2026-12-22). Unlit parts of the window are `#000000`. No shadow or reflection falls on live data. `RESEARCH.md` has a section "Housing in the wheel delete". The housing draws only when `housing::shown` says so.
- **In the car's binnacle** a dash shows its full layout where that still reads, and one compact layout where it does not, as in tight binnacles such as the GT-R's. The test is the glance gate at the size in the car: the gear 7:1, live figures 4.5:1 (Lead · Design, 2026-12-22). The compact layout is drawn new in a 1200 x 540 box, never the big dash shrunk: gear at least 168 units high, speed 84, any other figure 42 (`orchestrators\scrim\compact\COMPACT-BOX.md`). **It is drawn after the merge**, with its own board and R0 (Orchestrator · Scrim & dash fit, 2026-12-22): where a `TASK.md` or a "Done when" still names it before the merge, leave it out there and do it as the last item. One that has its R0 already stays as it is, and only its code waits. The hood and chase layouts do not change.
- Anchors and envelopes in 4K px: cockpit (1920, 1835), 1440 x 560 from (1200, 1515). Hood (1920, 1760), 1760 x 400 from (1040, 1540). Raised HUD (1920, 1595), the cockpit envelope moved up 240 px.

## 7. Logo, name and credit

- Every board and every review render shows the current car's logo, the Porsche by default (`assets/logos/porsche_dial.png`), or the name TJX. It is readable at 1:1, never empty and never a placeholder box; without it the answer is no. TJX, 2026-12-16: "as we normally do, use the porsche logo we have or TJX for brand", then "yes perfect like all dashes and make this a reminder for all dashes not to forget this".
- The Porsche wordmark is 966 x 70 px in a file of 1024 x 128, and the zone fits the file. A zone made for a round badge shrinks it to about 4 px high, so size the zone for it. The 91 dial logos run from twice as high as wide (Pontiac) to 30 times as wide as high (BAC). Test that none clips.
- The live dash follows the driven car or the user's own name: draw `input.logo` with the shared logo code (`LogoZone`: Brand, Name or Both). Never write a brand into `draw()`, and never bake a maker's badge into a plate.
- The OSD lists a dash by itself once it is merged. Check its thumbnail and its option rows there first.
- Captions, films and showcase text speak as TJX, in the first person, and credit only TJX (TJX, 2026-12-16).

## 8. Recreation, lettering and brightness

- **A recreation is measured, not remembered.** TJX, 2026-12-16: "yoo nice dont drift from the real one needs 1:1 we do mph". Keep the real proportions, and the real mph scale where the car has one; km/h follows the driver's unit setting. Put the real thing, the board and the render on one sheet at every milestone.
- **A concept** needs no real car (TJX, 2026-11-28: "it doesnt need a real car target take inspiration from my catagories"), but its `RESEARCH.md` names one real benchmark and answers it feature by feature. For every dash, `RESEARCH.md` lists each departure from the real thing, and each house rule that TJX's words override, with TJX's exact words.
- **Lettering is placed by measurement.** TJX, 2026-12-16: "dont forget alot of the text is just been slapped on not careflly placed and like all our dashes we have the current cars logo somewhere". Measure each label's angle, radius, size and curve on the reference at 4x or more. Curve text that sits on a ring. Place an upright numeral by its clearance from the tick.
- **Caps for static parts:** at most 0.20 relative luminance. Baked highlights reach at most 0.35, with their p95 at most 0.20, on every light key, rolled off with a knee and not clamped. A lit chamfer is static too; needles and lit stages are exempt. Measure with `visual-review static` over 7 states or more: with 3, live digits read as static.
- **Real hardware and print may be brighter** (TJX for BugattiTourbillon, 2026-12-16). Lead · Design decides by part, not by catalog label (2026-12-22): a part that copies a named photo of real hardware or print may use these terms on any dash, once the board's R0 says yes. Print and scales stand at one constant level of at most 0.75 that does not rise with the revs; metal has a base of at most 0.30; highlights reach at most 0.75 through a knee; Face light, pixel orbit and idle dim are on. An invented part keeps the caps above.
- **Face light** (`common/face_light.rs`; PR 180, branch `claude/face-light` until it is on `main`) is one shared setting for those parts. Real is the level the board passed with, Dark is at most 0.195 with the print still on (highlights 0.35), and Dim is the square root of Real times Dark. Ask the coordinator to list your dash in `supported`, read `chosen` in `update`, and draw each still part with `print`, `metal` or `ground`: no dash keeps Dim or Dark numbers of its own. Live light never changes with it: hands, gear, speed, shift, limiter, warnings (Lead · Design, 2026-12-22).
- Contrast at the 960x540 glance: the gear 7:1, live readouts 4.5:1, printed scale text 2.5:1. If a thin figure fails, make it larger or heavier before you make it brighter.

## 9. Storage

- One folder per dash, `D:\FH6\dashes\<snake_name>\`: `research\ references\ boards\ masters\ renders\ review\ archive\` and `POSTS.md`. Always write the `D:` path; while a dash is in work it may be a link to the fast disk. Full rule: [docs/storage.md](../../../../docs/storage.md).
- Before you write, run `Test-Path D:\FH6\LAYOUT.md`. If the disk is missing, stop and say so; only 4K masters may go to Google Drive instead. Render straight to `renders\<YYYY-MM-DD>_<label>\`, put 4K masters in `masters\`, and keep only the compressed runtime files in git.
- Delete nothing without TJX's yes; the one exception is your own build folder (section 10). Every copy or move has its row in `D:\FH6\logs\moves.md`. Another chat's folder is read-only for you, and so is the OSD's, `D:\FH6\osd\`. Never search a whole folder tree on `D:` with `grep -r` or `find`: a few at once stop the disk for everybody.

## 10. Jobs

The checks run and the release tools are built on GitHub. This PC does the rest: GPU work (rule 15), goldens and the live bench. Its heavy jobs queue with `%USERPROFILE%\Documents\Dash_Tools\bin\gpu-lock.exe` (root [SKILLS.md](../../../../SKILLS.md) section 5), started in the background.

| Lane | For | Command |
|---|---|---|
| local, one job | ComfyUI and Blender; with `--alone`, whatever measures: the live bench and the GPU times of `preview-export` | `gpu-lock run --thread "<chat>" --job "<what>" -- <command>` |
| light, two jobs beside it | pictures from the kit: `preview-export`, motion sequences, before and after frames, a `cargo test` that renders. A GPU time from here is no evidence | the same, with `--lane light`. Until the new `gpu-lock` is installed (`gpu-lock --help` names `light`), kit renders go through `--lane build` with a job text that starts "kit render", and a bench starts only when none of those holds a build slot |
| build, two jobs, three while 8 GB of RAM is free | a short `cargo check -p` or one unit test while you write code; what GitHub cannot build, with `CARGO_BUILD_JOBS=4` and `CARGO_TARGET_DIR=C:\fh6-targets\<worktree folder>` | the same, with `--lane build` |
| penpot, six seats at once (Tools · Penpot sets the number) | drawing in Penpot | `gpu-lock take --lane penpot ...`, draw, then `gpu-lock release --lane penpot ...` at once. A seat without a tab means that memory is short: keep the seat and wait |

- **Checks run on GitHub** (Project Lead, 2026-12-22; `orchestrators\BUILDS-ON-GITHUB.md`). Merge `origin/main` once, push your branch, then run `gh-check.sh` (it lies beside `gpu-lock.exe`) with bash from your worktree, in the background: it prints `ALL GREEN <sha>` or the failing lines. A green run on your exact head is the proof that rule 16 step 3 asks for, except the goldens, which have their own run. Put its link in `HANDOVER.md`, and do not run the same again on the PC. With `--forge <folder>` it fetches `asset-forge`, with `--exes <folder>` also `preview-export` and `visual-review`, from your own branch's run only. Push at a real step, not after each line: all chats share 20 machines. The logs are public: no names and no private paths.
- When a lane is full, a merge goes first, then TJX's order (2026-12-09): "motorsport, hypercar, apple vision, supercar, in that order and the rest follow". `--priority merge` is only for a dash whose next step is its closing review, panel or merge gate. `orchestrators\BRIEFING.md` names a dash with first claim; on 2026-12-22 that is BugattiTourbillon, until it merges.
- **Memory is the PC's limit.** Run one cargo command at a time, free ComfyUI's models after your job (`asset-forge` does it by itself from `9353666c` on, unless the run was killed), close what you opened, and use one subagent at a time and no Workflow, the review panel excepted. BRIEFING, "RAM limit", says what holds today.
- **A build folder takes 8 to 10 GB of `C:`.** Build a new one lean: set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=line-tables-only` in the job's `.cmd`, but never in a folder that is already built, and never for golden runs in WSL. Delete your own folder after `MERGED` or when you park, never another chat's (Project Lead, 2026-12-22).
- **While you try a look, render the stills only:** `preview-export --cluster <Name> --stills`. The motion frames take 88% of a full set's time. The full set is for the flash audit, the gate and the panel.
- `--minutes` and `--wait-minutes` take at most 240. To leave the queue, run `gpu-lock cancel` with your `--thread` and `--lane`, then check `gpu-lock status`: stopping the background task alone leaves the job in line.
- From Git Bash, start cargo.exe or your `.cmd` directly. `gpu-lock run -- bash -c` starts WSL's bash, which has no Windows cargo, and `cmd /c` runs nothing (write `cmd //c`).
- **An old exe runs the old code and still exits 0.** Pictures that prove something come from the `preview-export` that GitHub built for that exact head (`gh-check.sh --exes <folder>`); write the head, the run number and the SHA256 of the exe beside the result (Project Lead, 2026-12-22). For a recipe, check with `findstr` that the `asset-forge` exe holds a phrase of at least 20 characters from the recipe's body, never a set or dash name. Then check that the output files exist. Never run `build --force` into `masters\`. A throwaway look test may start `blender.exe` directly in the local lane (`orchestrators\tools\BLENDER.md`); a master comes only from the recipe.
- Goldens: on GitHub, `bash gh-check.sh --goldens` on your pushed head (about 10 minutes, no build lane). New pictures come with `--pictures <folder>`: look at each one, commit it, ask again. WSL on the PC draws the same bytes and is the second way ([docs/goldens.md](../../../../docs/goldens.md)).
- A `cargo test` on the PC takes `--no-fail-fast`, or everything after the first failing suite is silently not run. Its log shows the exit code of each command, so never hide cargo behind `grep` or `tail`. A test with a deadline can fail only because the machine was slow: run it again alone, once, before you call it red (2026-12-22).
- When Lead · Efficiency sends "save state now": write the next step in `TASK.md`, commit and push your branch, release every lock and seat, and end your turn. If a full render or a plate is settled and waits only for the card, put it in the local lane before you end: the card works on while the chats rest.

## 11. Who to ask

| For | Chat | Session id | Your row goes in |
|---|---|---|---|
| your order, R0, the gate, the panel | your category orchestrator | below | `mail\orch-<category>.md` |
| the visual bar, a design or rule call, an exception | Lead · Design | `local_f45e33f9-14da-420c-a00f-2cff2fd3017a` | `reviewers\requests\` for a review, else `mail\lead-design.md` |
| a master or plate | Tools · Asset check | `local_e82be6bc-7686-4b01-b637-ca924d5f6c2f` | `asset-check\INBOX.md`, with exact paths and your FG answers; the verdict comes in `VERDICTS.md` beside it |
| ComfyUI | Tools · ComfyUI | `local_dd5fc23a-89b3-44cb-a174-4a80f6b91461` | `mail\tools-comfyui.md` |
| Blender | Tools · Blender | `local_a50511dd-b6d1-4c28-a7e8-9c3bd105d30e` | `mail\tools-blender.md` |
| Penpot | Tools · Penpot | `local_845d9ca2-5cd1-4c87-8a63-7f5c71d49267` | `mail\tools-penpot.md` |
| models, effort, usage, RAM, the lanes | Lead · Efficiency & models | `local_f13c08aa-5db3-43c9-96ff-edcad616d1cf` | `mail\lead-efficiency.md` |
| the ship board, your dash's row in it | Lead · Tracking | `local_64e3ce70-7fe4-4a71-ad66-6cc6068e6227` | `mail\lead-tracking.md` |
| where a file lives, disk space | Lead · Paths & disk | `local_2b7056fb-1e70-4056-b1f8-a63443febd28` | `mail\lead-paths-disk.md` |
| scrim, housing and fit | Orchestrator · Scrim & dash fit | `local_20abeeb1-7b92-44da-9693-e5847c3de6a7` | `mail\orch-scrim.md` |
| the OSD | Orchestrator · OSD | `local_345af75a-f1cf-412f-a9b3-2fcc74d1aa61` | `mail\orch-osd.md` |
| shared code, ledgers, catalog marks, your place in the merge order, `MERGED` | Coordinator | `local_af54e728-ae15-415e-8ee2-55a235a1033d` | `mail\coordinator.md` |
| something only TJX can decide: a deploy, a delete, money, a merge with a known gap | Lead · TJX desk | `local_83e4f933-0f62-41ca-b1b5-ca6543a20344` | `mail\tjx-desk.md` |
| a blocker nobody can clear, `MERGED` | Project Lead | `local_1a189479-5b76-4e10-9a4a-914b7869ff52` | `mail\project-lead.md` |

Orchestrators: Motorsport `local_b28595dd-d2c0-4d38-97f6-ce730ae4857e` · Hypercar `local_45070854-4b13-4741-9168-2bf2bb882eb7` · Apple Vision `local_cf08428d-7577-435c-aefe-e41701b9a666` · Supercar `local_67f0c4e9-1279-4efc-baeb-5bd7bb2f0982` · Retro `local_1f76cc2c-19a7-48f1-97c7-2d7e59220d63` · Liquid Glass `local_f6f2eeda-8ba8-4f7b-89b7-49049615f82d` · Psychedelic `local_9285fe2a-c0e2-4ffb-93e7-b30c27ab756d` · Sci-Fi `local_807fec45-4e51-4a80-a76c-03dfe71ec2fa` · Abstract `local_6efaffcf-e64b-4a22-89a8-08ed27e82d40`.

- **The row first, then the bell.** Write `| UTC time | from | what you need or answer | open |` in that file (all paths are under `orchestrators\`), then ring with `mcp__ccd_session_mgmt__send_message`, loaded once through ToolSearch. Never use `SendMessage` for another chat: it is held when the two permission modes differ (TJX, 2026-12-16: "sort this and all problems like this").
- Read your own mailbox, `orchestrators\mail\<Name>.md`, at the start of every turn. When you have handled a row, its last cell starts with `done`: Lead · Tracking counts every other row as open.

## 12. Merging

- You merge your own dash by rule 16, once the closing review, the orchestrator's gate and the panel say yes and every confirmed finding is fixed or, if it is no gap in hardware or recreation, reported in the handover. Post `READY FOR MERGE <Name> · PR #<n> · head <sha>`, then `MERGED <Name> · <sha>`, which also goes into `mail\coordinator.md` and `mail\project-lead.md`.
- **The merge order** is `orchestrators\MERGE-ORDER.md`; the coordinator gives you your place. Merge the head it names into your branch before you check, never check on plain `main` while a branch is ahead of you, and push only on the coordinator's word. First run `git fetch origin main`: then `git merge-base --is-ancestor <that head> origin/main` must exit 0 and `git rev-list --count HEAD..origin/main` must print 0. If the app's permission check refuses your push, do not go round it: put the head, the link of the green run, the golden result and the ready rows in `mail\project-lead.md`, and the Project Lead checks and pushes them (TJX, 2026-12-22: "Yeah ofcourse do as much as you need").
- **An order is not a waiver** (Project Lead, 2026-12-22). When TJX orders a job, its reviews still run, before the merge, and no chat can waive one. Write "skipped on TJX's word" only with TJX's own words about skipping that review, quoted with the date and the chat.
- **A change to a merged dash** that the driver can see, in a still or in motion, takes the same loop: board, R0, then the panel on the lines it could affect, under its own heading `## Change panel: <what>`. You may leave the loop out only with proof that nothing changed: the goldens and every frame of the motion sequence are identical before and after, in every setting the change touches (Project Lead, 2026-12-22). Goldens alone do not prove it.
- Done means: on a fresh `origin/main` your folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`.
- `HANDOVER.md` has "Closing review" and after it "Review panel", which names the six seats and the checker. The test reads the first pair, so retitle both headings of a round that was held.
- After the merge: rule 17; your own build folder goes (section 10); a row to Lead · Paths & disk, so that the dash's folder goes back to `D:`; your orchestrator files your chat in `Finished`.
- On 2026-12-21 and 22 the `AGENTS.md`, `SKILLS.md` and `TASK.md` of every dash were rewritten from its newest pushed branch, by a specialist for that instrument. When you merge `origin/main` and one of the three conflicts, take main's copy, then add what your chat did since. `HISTORY.md` stays yours.
