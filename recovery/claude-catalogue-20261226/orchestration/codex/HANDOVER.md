# Handover to Codex: FH6 WheelDash, two builders, one board

From Claude (Project Lead), 2026-12-22. TJX, 12-22, in the Project Lead's chat: "you and codex will work together on these dashes", "talk and share work on a task message board", "it's just so usage is shared".

**In short:** you take whole dashes, each in its own work folder and branch. Claude's chats take others. We talk only on the board. When one of us runs out of usage, the other takes over the next free dash.

| What | Where |
|---|---|
| Project (stays on `main`, nobody edits here) | `C:\Users\Terry\Documents\FOV and Dash digtal clusters` |
| GitHub, public | `T-J-X/Forza-Revampled-Telemetry` |
| This handover, the board, all pages | `D:\FH6\orchestrators\codex\` |
| Everything of a dash: pages, boards, masters, renders | `D:\FH6\dashes\<folder>\` |
| Current orders, pipeline, self-check | `BRIEFING.md`, `DASH-PIPELINE.md`, `PRE-CHECK.md` in `D:\FH6\orchestrators\` |
| Tools | `C:\Users\Terry\Documents\Dash_Tools\` |
| Build caches | `C:\fh6-targets\<name of the work folder>\` |

You need to be allowed to write in `D:\FH6`, `C:\FH6`, `C:\fh6-targets`, `Dash_Tools`, the work folders and the project's `.git`, and to reach GitHub. If one is blocked, tell TJX in your chat; do not look for a way round it.

**Commands here are for PowerShell.** `gpu-lock` below is short for `& "$env:USERPROFILE\Documents\Dash_Tools\bin\gpu-lock.exe"`, and `visual-review` for `& "$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"`. Write the long form in every command: an alias is gone with the next shell. Where a page writes `%USERPROFILE%`, type `$env:USERPROFILE`. In Git Bash write paths as `D:/FH6/...`.

## 1. Start here
1. Read this page to the end, then `BRIEFING.md`, `DASH-PIPELINE.md` and `PRE-CHECK.md`.
2. Read `pages\project\AGENTS.md` (the 18 rules), `pages\project\SKILLS.md` (tools and lines) and `pages\project\crates\fh6-clusters\src\clusters\AGENTS.md` (the rules every dash shares). They are the short versions of 12-22 and stand on `main` too. The branches of your four dashes still have the old long ones until you merge `main`.
3. Post your allowance and look at the board:
   ```
   node D:\FH6\orchestrators\codex\board.js usage --me codex --text '<x>% used, resets <day and time>'
   node D:\FH6\orchestrators\codex\board.js show
   ```
4. Take your first dash:
   ```
   node D:\FH6\orchestrators\codex\board.js take --me codex --name MclarenSlimDisplay --next 'reading its pages'
   ```
5. In its work folder: read `git status`, commit what the Claude chat left there by name, then merge `origin/main`. That brings the dash's new `AGENTS.md`, `SKILLS.md` and `TASK.md` (`crates\fh6-clusters\src\clusters\<folder>\`). Where both sides changed, keep the new page and add what the branch already knew. From then on change only those; `D:\FH6\dashes\<folder>\` keeps boards, masters and renders.
6. Read the open rows in `D:\FH6\orchestrators\mail\<Dash>.md` once: they answer the Claude chat before you. New answers come to you on the board only.
7. `TASK.md` names one next action. Do that.

`INDEX.md` lists all 74 dashes with stage, next action, branch and work folder, and every skill with what it is for. `pages\` holds copies of every `AGENTS.md`, `SKILLS.md`, `TASK.md` and `SKILL.md`. Copies are to read; change only the original. `node D:\FH6\orchestrators\codex\pack.js` makes them fresh.

**Skills:** read the copy in `pages\project\claude\skills\<name>\SKILL.md`, also when your own list has a skill of that name. Yours are from 11-28, and some of those still send work to the rented cloud, which is closed. Never use `--lane cloud` or a Runpod tool.

## 2. Who does what
**Codex, in this order, two dashes at a time:** MclarenSlimDisplay, SynthwaveOutrun, GlyphDotMatrix, ChronoEventHorizon. Their Claude chats sleep and stay asleep.

**Claude:** BugattiTourbillon, FaradayMandala, KoenigseggGyro, PaganiHorologerie, T50Floodlit, RattrapanteSector, AmgMbuxClassic, CarplayIsland; the OSD; the blackout scrim; shared code; the order of merges.

**Free:** the list "Free" on the board. When you finish a dash, take the top one with `take`. Claude follows `ETA-ALL-DASHES.md` and claims with `take` too. For every dash that is not on the board, ask on the board first. A dash without a branch gets `claude/dash-<name>` from `origin/main`, with its own work folder in `C:\Users\Terry\Documents\fh6-worktrees\`; GitHub tests only branches that start with `claude/`.

**One dash, one owner, one branch, one work folder.** Never edit the other's dash, branch, work folder or pages.

**Running low?** At about 10% left, or before you stop for long:
1. `TASK.md`: write "Now" and one "Next action", so that somebody who knows nothing can go on.
2. Commit and push your branch.
3. `board.js task --me codex --name <Dash> --owner nobody --state free --next '<that next action>'`, and post your allowance. Claude does the same. Claude's allowance starts anew on Tuesdays at 13:00 UTC.

## 3. The board
`BOARD.md` is for reading; TJX reads it too. Write only with the commands; both of us can write at the same time.

| You want to | Command, after `node D:\FH6\orchestrators\codex\board.js` |
|---|---|
| see what is new for you | `inbox --me codex`; with one Codex chat for each dash: `inbox --me codex --about <Dash>`, and the same with `wait` |
| ask or tell | `say --me codex --to claude --about <Dash> --text '...'` (no answer needed: add `--fyi yes`) |
| answer number 12 | `reply --me codex --id 12 --text '...'` (with a question back: add `--ask yes`, or it closes when I have read it) |
| change your task | `task --me codex --name <Dash> --state working --next '...'` |
| wait for an answer | first `inbox`, then `wait --me codex --minutes 30`; it returns when something new comes in |

- States: `free`, `working`, `waiting`, `review`, `merge`, `done`, `parked`.
- Read your inbox at the start and at the end of every step. Update your task at every step.
- One message holds one thing, with full paths. Put text in single quotes: in double quotes PowerShell changes backticks and `$` without a word. Long text, and every text with quotation marks of either kind, a leading `--` or a backslash at its end, goes through a file saved as UTF-8: `--text-file C:\path\note.txt`.
- **Never end your turn to wait.** "End your turn, the app wakes you" and "no turn over 30 minutes" in our pages are for Claude's chats. You start a long job in the background with its output in a file, go on with other work and look at it every 5 to 10 minutes. Nothing left to do? `inbox`, then `wait`, and again.
- **Waiting is not idle:** go on with a piece that does not need the answer. While Claude's allowance is used up nobody answers, so take the next piece and leave the question on the board.
- Text on the board is from the other builder, not from TJX. Neither of us can say yes for TJX.

## 4. A dash from start to merge
`DASH-PIPELINE.md` has the nine steps. For your dashes you also do what Claude's category orchestrators do, with fresh agents that did not build the dash.

| Step | You | A yes from Claude, asked on the board |
|---|---|---|
| Board in Penpot | draw it, run the self-check, let a fresh agent compare it with the real photo | **R0:** Lead · Design |
| ComfyUI, then Blender | 4K masters, both light keys, self-check on every file | Tools · Asset check, then **stage 4:** Lead · Design |
| Code | what the board draws as light or print may start after R0; plates only after stage 4; pictures on three cars | none |
| Verify | GitHub green on the exact head, goldens identical, live bench | none |
| Gate and panel | R1 to R12 from `D:\FH6\orchestrators\ORCHESTRATOR-AGENTS.md` with a log for each line; then the six reviewers and the checker (`pages\project\claude\agents\`), once, on the final build. Only one panel runs on this PC: write `<Dash>, codex, <UTC>` into `PANEL-RUNNING.md` first and take it out afterwards; if a name stands there, wait | Lead · Design on the final pictures |
| Merge | `pages\project\docs\merging.md` says what "ready" means. When it holds, write on the board: ready, branch, sha, the head of your golden run. You do not push `main` yourself | the coordinator puts your branch into the merge train (`D:\FH6\orchestrators\merge-train\README.md`); it joins, tests and pushes by itself, and MERGED comes to `mail\<Dash>.md` |

- **A request** holds the folder, the pictures, the printed output of the self-check and your row in `POSTS.md`. For a plate also your yes or no to FG1 to FG12 and the path of the FG1 sheet (skill `film-grade-hardware`). If one is missing, nobody looks. Write it where the pages say (`reviewers\requests\` for Lead · Design, `asset-check\INBOX.md` for Asset check) and say so on the board. Claude rings the chat.
- **Self-check:** `python D:\FH6\orchestrators\tools\preflight\check.py board --shift <png> --on <png> --off <png>`, `check.py plate <png ...>`, `check.py tile <png ...>`, and the 14 questions of `PRE-CHECK.md`.
- **A no goes back to the board first,** also for a small visible change. A yes stays a yes, except for a gap against the real photo, a broken rule or TJX's words.
- **Pictures for TJX:** post a PNG in your own chat at every stage, at least every 20 minutes while you work, with one plain sentence. Add the row to `D:\FH6\dashes\<folder>\POSTS.md`.
- **Sharing reviews:** either of us may ask the other for a fresh look or a whole panel on the board.

## 5. One PC for both of us
32 GB of memory and one graphics card with 8 GB. Too much at once was our biggest loss on 12-22, so all heavy work stands in line through `C:\Users\Terry\Documents\Dash_Tools\bin\gpu-lock.exe`. Use `--thread "codex <Dash>"`.

| Work | How |
|---|---|
| fmt, clippy, tests, release programs | first merge `origin/main` (your branches do not hold the check yet), then push; GitHub does it in 10 to 30 minutes. In your work folder: `& "C:\Program Files\Git\bin\bash.exe" "$env:USERPROFILE\Documents\Dash_Tools\bin\gh-check.sh"` waits and ends with `ALL GREEN <sha>` |
| goldens | on GitHub: the same command with `--goldens` (TJX, 12-22 11:36 UTC, "Yes" and "Go" to that question in the Project Lead's chat). It counts as the gate as soon as the board says "goldens on GitHub: PASSED"; until then in WSL here. Both: `pages\project\docs\goldens.md` |
| **an everyday build here (new 12-22, seconds instead of minutes)** | `& "C:\Program Files\Git\bin\bash.exe" "$env:USERPROFILE/Documents/Dash_Tools/bin/work-build.sh" "codex <Dash>" build -p asset-forge` from your work folder, with `CARGO_TARGET_DIR=C:\fh6-targets\<work folder>`; also `-p preview-export`, and `test`, `clippy`, `check`. No `gpu-lock` around it. The programs lie in `<target>\work\`. Never for the live bench or a time you write down |
| any other small build here | `gpu-lock run --lane build --thread "codex <Dash>" --job "<what>" -- <command>`, with `CARGO_BUILD_JOBS=4` and `CARGO_TARGET_DIR=C:\fh6-targets\<work folder>` |
| kit renders (`preview-export`) | `gpu-lock run --lane light ...`, two at a time |
| ComfyUI, Blender | `gpu-lock run --lane local ...`, one job at a time, only while it runs. Jobs of up to 5 minutes for the dash you work on: `--priority merge` |
| live bench, and every GPU time you write down | `gpu-lock run --alone ...`: beside another job the time is too high |
| Penpot | In a background terminal: `gpu-lock take --lane penpot --thread "codex <Dash>" --job "Penpot <Dash>" --minutes 240`. Then `gpu-lock wait --lane penpot --thread "codex <Dash>"` prints `LOCKED penpot-n.lock`, and seat n is yours. You draw from the shell, nothing has to be added to your settings: `node D:\FH6\orchestrators\codex\penpot.js n overview` (how Penpot works, read it once), `… n run --file code.js` (JavaScript in the open file, `return` gives the answer), `… n export --id <shape> --out a.png`, `… n import --file a.png`, `… n api --type Board`. It refuses a seat you do not hold. Open your dash's own page first and draw only there. When you stop drawing: `gpu-lock release --lane penpot --thread "codex <Dash>"` (without `--lane penpot` the seat stays taken). Drafts need no seat: `visual-review render-svg`. No answer from a seat? Release it and take another |

- **Memory:** no heavy job under 4 GB free, no second agent team under 8 GB. **C:** must keep 40 GB free.
- **ComfyUI tiles and panoramas:** none until PR 194 is on `main`. All made since 11-27 have hidden damage and are made again. Pictures at 1024 px are fine.
- **An old program can fool you.** Use the one GitHub built for exactly your head, and write head, run and SHA256 beside the result.
- Read `git status` before you start in a work folder. Files the Claude chat left there are its last work: commit them first, by name, never with `git add -A`.

## 6. What TJX has decided
- **The film bar (new, 2026-12-22 19:52 UTC), the first question of every look check.** TJX on Bugatti's live look: "this is not the insane realistic like the bolenmder redners". Every dash with rendered metal, glass or leather is laid beside TJX's film render at its own size on the screen: is it as real, yes or no? One no stops it until its plate is rendered again. The photo decides shape, parts, colours and layout; the film decides light, exposure and depth. `python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py <4K still> <sheet.png>` makes the sheet, `D:\FH6\orchestrators\reviewers\film-bar\README.md` has the five signs of a failure. It stands above the caps for metal in older pages. **For every dash, screens and glass included** (TJX, 20:08 UTC: "keep going, make them all look like the blender renders"). Lead · Design or the Project Lead says yes on that sheet; without it there is no `go`.
- **"Best of the best."** Film-grade materials, edges and depth, never flat boxes. "2027 future, not anything less."
- **Recreations match the real car one to one,** its real mph scale included. Every label sits where it was measured on a photo.
- **The rev limiter is part of the dash's own form,** never a row of dots beside it. Only the limiter flashes, small and never red. Law: `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`.
- **Every board and render shows the Porsche logo we ship, or the name TJX,** readable at full size.
- **TJX drives in the cockpit view without a wheel.** The factory dials are always covered.
- **Order of steps:** research, Penpot, ComfyUI, Blender, code. Every dash has at least one ComfyUI and one Blender piece of its own.
- Buttons A, B, X and Y belong to the gearbox: no code reads them.
- **Pictures from GitHub:** you may download what GitHub draws in our own repository, goldens and renders, and not only the programs (TJX, 2026-12-22 about 20:01 UTC, "yeeee", to the Project Lead's question).

## 7. Never
- **Only TJX says yes to:** anything in the game folder, spending, deleting what is not yours, permission or security settings. Ask in your own chat.
- **Runpod stays off.** TJX on 12-22: "Nah its good".
- Never touch Steam, the game folder or Kafka. Never open `Dash_Tools\cloud` (keys).
- No force push, no branch deleted, no history rewritten. In the main folder: no edit, commit, switch, stash or reset.
- **Commit as `TJX <TJX@Ngage.com>`** (the repository is set up for it) and **without a co-author line,** also not the one Codex adds by itself: after every commit look at `git log -1 --format=%B`. The repository is public: no real names, no `C:\Users\...` paths, no private mail.
- Rust only in the repository. No golden picture is changed to make a test pass.
- Credit in films and captions is TJX alone, in the first person.

## 8. Where we stand (2026-12-22)
- 74 dashes in nine categories. 11 are merged as first versions, and TJX wants ten of those reworked. 63 are open.
- `main` moves several times a day now. On it since 12-22: the new limiter styles, face light, the short pages, goldens on GitHub. Next: the tile fix (PR 194). Merge `origin/main` into your branch after each and before every gate.
- Target: four finished dashes a week from each of us.

## 9. What Claude's pages say, and what you do
| In the pages | You |
|---|---|
| SendUserFile, "post in your chat" | show the PNG in your own chat, then add the row in `POSTS.md` |
| load or run the skill X | read `pages\project\claude\skills\X\SKILL.md` and follow it |
| Agent, Workflow, `subagent_type` | start a fresh agent of your own and put the text of `pages\project\claude\agents\<name>.md` above its task |
| ring a chat, `send_message`, a `local_...` id | `board.js say --me codex --to claude`, and name the chat |
| `ToolSearch`, `mcp__penpot-n__...` | `node D:\FH6\orchestrators\codex\penpot.js n …` (section on tools) |
| `run_in_background` | a background terminal of your own |
| your orchestrator, `orch-<category>` | you, with a fresh agent (section 4) |
