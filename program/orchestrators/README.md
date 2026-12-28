# Who runs what

## Cloud dashboard qualification

Use the latest verified `origin/main` tree. The 2026-12-28 signed reference [`383fa6c9`](https://github.com/T-J-X/Forza-Revampled-Telemetry/commit/383fa6c9fb4a5f0dbc61f86f698a9436c2090438) passed [nine checks](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/52134492837). The later rebased source stack [`fb2d417b`](https://github.com/T-J-X/Forza-Revampled-Telemetry/commit/fb2d417b2c8b4c6f7528870334bfb6f61b15a072) passed [its hosted checks](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/52227482606); its exact original owner-signed history is preserved in [`archive/fh6-owner-stack-16-36-readme-20261228`](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/archive/fh6-owner-stack-16-36-readme-20261228). The later guide-only main update [`7a79e2c8`](https://github.com/T-J-X/Forza-Revampled-Telemetry/commit/7a79e2c8ddfab7353ba77c608ce95156a4b9ea8b) has the exact tree of [`archive/fh6-owner-guide-37-20261228`](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/archive/fh6-owner-guide-37-20261228). Do not describe a rebased commit as preserving its original signature: verify tree equality and the separately archived owner signature. These are source records, not design or runtime sign-offs. Save any interrupted source and test evidence in the existing isolated worktree before updating. Fetch `origin/main`, verify its commit and tree, then compare the actual paths with any pending review. Keep only the outstanding changes. [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) carries **18 open visual decisions**. Follow the linked original findings even when their issues are closed. The [15 source checkpoints](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/300) already landed. [#94](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/94) remains in history. Preserve the [restored font path and Petals placement correction](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/302) and the checker’s exclusion of fenced examples. For this cloud assignment the scope and handoff below supersede the desktop build, seat, commit, push and merge instructions. The dated roster records the desktop workflow.

### Pick up one dashboard

1. Find its category and folder in the [74-row catalogue](../phases/07-cluster-factory/CATALOG.md#build-order). The category orchestrator owns unassigned work in that category. The coordinator names one builder for one bounded task, checks existing worktrees and records the owner, base, branch, review ref if any, next evidence and blocker in that folder’s `TASK.md`. Use the catalogue for routing. Its build marks and auto-chain describe the desktop process. Only the coordinator reconciles shared status. Cloud builders update their own task and history. Use the existing `TASK.md` in each folder and the single issue above. Do not open replacement issues or copy the queue.
2. Read the [shared rules](../../crates/fh6-clusters/src/clusters/AGENTS.md), the folder’s `AGENTS.md`, `SKILLS.md`, `TASK.md`, recent `HISTORY.md` and any `DEVELOPMENT.md`, including under `development/`. Check the latest ruling, accepted board, original masters and rejections before using an older task list. Protected studies stay inactive. Preserve asset paths and previous approvals. Append evidence and open decisions to the existing history.
3. Use one isolated worktree per independent task. Reuse its branch if already active. For new work use `codex/qualify-<dash>-<short-base>`. Compare to the verified base tree and its signed receipt where applicable, never revive a retired PR branch or promote a recovery tree wholesale. Check [tools and dependencies](../../SKILLS.md#cloud-dashboard-tools) first. Keep Trial 11, OSD, FOV, the shared renderer, game installation and the desktop completely separate. No rented compute or remote GPU.

### Next checks in issue order

The first 15 checkpoints covered 13 dashboard sources and two sets of guidance. The later source stack includes separate GT7 Hood entry and telemetry and Kinetic Liquid Metal fallback handoffs; their remaining visual decisions and the v15 checks are still separate from source integration. For the first plate comparison, Skyline v4.2 passed board review only. Pair each unit with its own light layer. The fourth-gear limiter in `rev_d` reads 163 mph and the fifth in board `03` reads 152 mph. Compare both with their original print, and check placement at native size before judging the glance.

| Original findings | Bounded evidence before advancing |
|---|---|
| #95–98 | Check Valkyrie’s scale and lamp pairs, Porsche’s R2 angles and surface section, Liquid Glass’s one-rod states and Vision Spatial Glass’s depth and shift limits. Preserve the board and photo gates. |
| #99–103 | Test the Superscreen wall map, confirm GT7 Hood’s strip timing, register Bosch’s outline, measure RetroCyber’s dormant moulding and verify Tesla’s source views. No rejected plate promotion. |
| #104–108 | Keep DriftGlass dormant pending its film comparison. Check Skyline’s bow clearance and Cymatic’s paired sand masters. VernierLoupe stays paused. The withdrawn AMG ONE v7 proposal stays out. |
| #109–112 | Check Faraday’s plate against its reference, Supersport’s bend and type clearance, VisionPetals’ motion and compact fit, and the two limiter phases against Kinetic Liquid Metal’s shift. |

### Check and hand off

From the repository root, record `git ls-remote origin refs/heads/main`, `git rev-parse HEAD`, `git worktree list`, `rustc -Vv` and `cargo metadata --locked --offline --no-deps --format-version 1`. The last command checks manifests. A locked build proves whether the dependency cache is complete. Example for an already provisioned cloud worker, in an available build slot, with the actual module name substituted:

```text
cargo test --locked --offline -p fh6-clusters --lib porsche_analog
cargo test --locked --offline -p asset-forge porsche_analog
cargo test --locked --offline -p fh6-core --test golden_telemetry
cargo test --locked --offline -p fh6-clusters --test dash_gates --test placement_gate --test review_panel_gate
cargo clippy --locked --offline -p fh6-clusters --lib --tests -- -D warnings
git diff --cached --check
```

Verify the named tests actually ran. Describe any isolated test wiring for inactive source. Keep full-resolution controls, both held states, the 960 × 540 glance and required motion, flash and performance checks with their exact inputs. Follow [the acceptance checklist](../phases/07-cluster-factory/CLUSTER_PROMPT.md) for the relevant stage. Windows, hardware timing, approved goldens, R0, Asset check and the [six independent leads and checker](../../.claude/skills/fh6-visual-review/references/panel.md) remain distinct gates. Record missing evidence as open. Use bounded workers when slots are limited and reserve the final panel for the same final head.

For each independently reviewed increment, stage explicit paths only. Record parent, target branch, `git write-tree`, the full-index binary-safe source diff, checks, provenance, blockers and SHA-256 digests. Replay the patch against the parent in a clean index and compare trees. Send the private packet to the owner’s signing workflow. No owner commit, push, merge, branch deletion or deployment from this cloud lane. Continue independent work while signing is pending. If the parent moved, reconcile overlapping paths, retest affected changes and issue a new exact tree before signing.

[Hosted checks](../../.github/workflows/check.yml) run on pushes to `main` and `claude/**` outside the ignored documentation paths. The owner can run the workflow manually on an exact signed review ref. A `codex/**` push alone will not start it. Verify the tested head and the jobs the plan selected. Cite the run for that head separately from the parent run and any cloud results. A docs-only diff still needs link, scope and replay checks.

## Desktop roster and history

How the program runs since 2026-12-01: the pinned Project manager chat, its three assistants, the orchestrators, the coordinator and the design sign-off board. AGENTS.md rule 18 points here. The chats live in the Claude desktop app on the PC, and their status files are on the FH6 drive under `D:\FH6\orchestrators\` (`docs/storage.md`). The chats and their jobs were checked against their transcripts on 2026-12-08. `REWORK.md` records TJX's ask from the cloud chat, which has not reached them yet.

> **2026-12-21: nine helper chats were closed,** each finished or replaced (TJX: "all other open chats to be closed if not needed"; AGENTS.md rule 13):
> - Design sign-off board: its pull request #113 is merged, and Lead · Design took over its job.
> - The old Project manager: replaced by the Project Lead.
> - Parked kit text fix: its fix is merged; the parked extra stays in draft pull request #94.
> - Design review staffing: replaced by Lead · Design.
> - Tracker auto-update: replaced by Lead · Tracking.
> - Board building workflow, thread validation, PC usage and WinMgmt restart: finished.
>
> The chart and the tables below show the roster of 2026-12-08. Since 2026-12-09 the Project Lead and its staff do the work of the Project manager and the `pm-` assistants ("Chat ids" below). Who to ask now, with session ids: section 11 of [the rules every dash shares](../../crates/fh6-clusters/src/clusters/AGENTS.md).

## TJX's words

- Project manager chat, 2026-12-01: "Perfect you are project manager"; "okay your inchare"; "get an assistant to do tracking for you"; "The tracking Assistant has aassistant and that queues jobns"; "give it a section called assistants to the manager"; "and an assistant that ensures that everything has a model that it needs higher if struggle"; "Get also an orchestrator for the OSD"; "Clusters need sub sections with there catagoreys, they should be placed in there".
- Design sign-off board chat, 2026-12-01: "i want the master project manager orchestrator pinned only. any new penpot orchestrators replace the old so can be archived. The research and dev for a faster pipeline and in rust should be going".
- Cloud chat "Project pruning and orchestrator setup", 2026-12-01: "the cluster catagorey will now have its own orchestrator. that will have its own orchestrator for queing"; "Cluster chats should now me moved into there sub section catagogoreys also. github should be updated"; "everyone needs rework and everyone needs to be lighter on the gpu with no quality loss" (`REWORK.md`).
- Project manager chat, 2026-12-08: "okay so as project manager we are no longer using runpod. we will do all modelling through comfyu ui and blender the same process as before on my local gpu as my funds ran out".

## Chat ids: the Project Lead, its staff and the Tools chats

Since 2026-12-09. The details are Update 14 in `D:\FH6\orchestrators\BRIEFING.md`.

- **The Project Lead** (`local_1a189479-5b76-4e10-9a4a-914b7869ff52`, pinned) runs the programme and replaces the Project manager. Message it only with `MERGED <Name> · <sha>`, a finished master or board (with its path), or a blocker you cannot clear, in one line each.
- **Its staff** (sidebar section `Lead · Staff`):
  - Lead · TJX desk (`local_83e4f933-0f62-41ca-b1b5-ca6543a20344`): TJX's one inbox; it routes TJX's requests to owners and chases them.
  - Lead · Design, the reviewers (`local_f45e33f9-14da-420c-a00f-2cff2fd3017a`): the visual bar, delegated design calls and the rev-limiter rule.
  - Lead · Tracking (`local_64e3ce70-7fe4-4a71-ad66-6cc6068e6227`): the 2-hourly ship board.
  - Lead · Efficiency & models (`local_f13c08aa-5db3-43c9-96ff-edcad616d1cf`): usage, models and effort, the 3070 lane, RAM and disk. It replaces pm-models and pm-queue; the Disk space chat reports to it.
- **The Tools chats** (send tool problems straight to the owner, never to the lead or TJX):
  - Tools · ComfyUI (`local_dd5fc23a-89b3-44cb-a174-4a80f6b91461`): 127.0.0.1:8188, models, nodes, VRAM, stuck jobs.
  - Tools · Blender (`local_a50511dd-b6d1-4c28-a7e8-9c3bd105d30e`): Blender 5.3, the hero library, the MCP bridge (127.0.0.1:9876), stuck jobs.
  - Tools · Penpot (`local_845d9ca2-5cd1-4c87-8a63-7f5c71d49267`): the writers, seats and the MCP version.
  - Tools · Asset check (`local_e82be6bc-7686-4b01-b637-ca924d5f6c2f`): the asset gate below.

## The chart

```
TJX
├── Project manager (pinned) ── passes TJX's changes to every chat (BRIEFING.md)
│   ├── Assistants to the manager: pm-tracker, pm-queue (reports to pm-tracker), pm-models
│   ├── orch-github · orch-reviewers · orch-osd · orch-pipeline
│   └── nine category orchestrators, orch-<slug> ── research and boards ahead of each dash
├── the coordinator (Documents) ── dash threads, one resumed per merge, filed in Clusters · <Category>
├── the design sign-off board ── re-reviews every built dash, reworks the merged ones
└── Penpot and cloud tools monitoring ── the ten Penpot writers and the hourly tool round
```

The Project manager started the chats drawn under it. The coordinator, the board and the tools monitor keep the jobs they had, and take its updates like every chat.

## Who owns what

Status files are under `D:\FH6\orchestrators\` unless the row says otherwise.

| Chat (sidebar title) | Short name | Owns | Keeps |
|---|---|---|---|
| Project manager (pinned) | the PM | The program: it passes TJX's changes to every chat, sets the pace, runs the 97% watch (rule 1; the Design review staffing chat handed it over on 2026-12-08) and is the one chat that installs skills and MCP servers. | `BRIEFING.md`, with its numbered updates |
| PM · Tracking assistant | `pm-tracker` | TJX's updates every 30 minutes, written to read on a phone, and an hourly visual of progress, issues and time estimates. It reads and reports only. | `tracking\STATUS.md` and the tracker page |
| PM · Job queue | `pm-queue` | The `gpu-lock` lanes: holders, waiters, nudges, free RAM and disks, and how many Penpot writers may open. It never kills a process or releases another chat's lock. | `queue\QUEUE.md` |
| PM · Model assistant | `pm-models` | Each chat's model and effort: one step up on evidence of struggle (the same check failing three times, a finding left unfixed twice, a design rejected twice). | `models\MODELS.md` |
| Orchestrator · GitHub | `orch-github` | Branches, pull requests and worktrees, a green `main`, the drive layout (`docs/storage.md`) and the clean-up lists it prepares for TJX's yes. | `orch-github\STATUS.md`, `D:\FH6\LAYOUT.md` |
| Orchestrator · UI/UX reviewers | `orch-reviewers` | One queue for design reviews on request (boards, direction, rework, spot and evidence checks), one reviewer per request, findings back to the chat that asked. | `reviewers\QUEUE.md`; requests in `reviewers\requests\` on the `REQUEST.md` form |
| Orchestrator · Supercar, Hypercar, Motorsport, Retro, Liquid Glass, Apple Vision, Psychedelic, Sci-Fi, Abstract | `orch-<slug>` | Its category: the research and Penpot boards of each dash before its thread starts, the category kit (`program/phases/07-cluster-factory/categories/<slug>/AGENTS.md` and `SKILLS.md`, on the category's draft pull request until it merges), findings for its building threads, and keeping its dashes apart. It builds no dash. | `orch-<slug>\STATUS.md`; each dash's `TASK.md` and `HISTORY.md` |
| Orchestrator · OSD | `orch-osd` | The OSD (`crates/fh6-osd`): an audit, the benchmark, boards for `orch-reviewers`, then the batches TJX picks. | `orch-osd\STATUS.md` |
| Orchestrator · Pipeline R&D | `orch-pipeline` | Getting a dash from start to merged faster with tools in Rust, without lowering the bar or skipping a review; first `visual-review render-svg` (on `main` since 2026-12-08), which draws an SVG board to a 4K PNG on the CPU, with no browser, Penpot writer or GPU lock. | `orch-pipeline\STATUS.md` |
| Documents | the coordinator | Starting and resuming dash threads (`CATALOG.md`, "The auto-chain"), the ledger, and the chores after each merge. | `%USERPROFILE%\Documents\Dash_Tools\dash-chain\state.json` |
| Design sign-off board (closed 2026-12-21) | the board | Re-reviewed every built dash on 1:1 tiles (one GitHub issue each, #95 to #112, which keep the findings) and planned the reworks of the merged ones, `PorscheAnalog` first. Its bar for GPU time was "not slower than now"; `REWORK.md` records TJX's "lighter", which had not reached it. A rework is now the dash's own chat's. | `signoff\STATUS.md`, `signoff\board\` |
| Penpot and cloud tools monitoring | the tools monitor | The ten Penpot writers and their export, call and hold helpers, the fixes for Penpot problems other chats report, and an hourly tool health round (writers, lanes, disks, RAM). | `cloud\STATUS.md` |

Other chats work beside these, such as kit fix threads, the quality audit chat and the disk clean-up chat; `pm-tracker`'s status file lists every chat.

## Where a question goes

| Question | To |
|---|---|
| Anything only TJX can answer | TJX, in your own chat (AGENTS.md rule 1). Lead · Tracking lists what waits on TJX. Nobody answers for TJX. |
| A dash's research, board or category kit | That category's orchestrator. |
| Starting, pausing or resuming a dash thread | The coordinator. |
| Shared code: the kit, `common/`, `fh6-core` | The coordinator, as a note in your thread (CLUSTER_PROMPT.md, "Messages"). |
| A review of a board, a direction or a fix | `orch-reviewers`, on its `REQUEST.md` form. |
| A merged dash's sign-off or rework | Its category orchestrator: the rework runs in the dash's own chat (CLUSTER_PROMPT.md, "The dash pipeline and the review loop"), from the findings on the dash's issue. A design call goes to Lead · Design. |
| A lane that waits too long | Lead · Efficiency & models, which nudges the holder; it never releases another chat's lock. |
| A dead Penpot lock, a Penpot writer that hangs, or an export that fails | Tools · Penpot. |
| A branch, a pull request, a worktree or the drive layout | `orch-github`. |
| A chat that struggles at its model or effort | Lead · Efficiency & models. |
| Anything else, or a clash between two chats | The Project Lead. |

## Queues and pace

- **Dash threads:** up to 12 dashes hold a slot, and `CATALOG.md` ("The auto-chain") runs 3 dash chats at once (TJX, 2026-11-29: "Pace, 3 at once"). On 2026-12-01 TJX told the coordinator "Keep running" (every chat keeps running; nothing is paced beyond one resume per merge), and its ledger showed four dash chats running on 2026-12-08. The coordinator resumes the next paused dash when a dash merges (TJX: "Resume 1 per merge"; a kit merge does not count), in the resume order kept in its ledger.
- **Work ahead:** while the pace allows (below), each category orchestrator researches its next dashes in build order and draws their boards for `orch-reviewers`, so a dash thread starts on finished research and a reviewed board.
- **Heavy jobs:** every ComfyUI, Blender, render and golden job, every cargo build and every Penpot writer goes through `gpu-lock` (`SKILLS.md` section 5): the PC's card runs one job at a time, the build lane has three seats, and the Penpot lane has ten writers. `pm-queue` watches the lanes. The cloud lane is closed (TJX, 2026-12-08; AGENTS.md rule 15). At 23:20 UTC on 2026-12-08 TJX lifted the pace hold and ordered rendering on the PC's RTX 3070 Ti, in the Project manager's chat: "get all the orchestrator to know this and start rendering" (`BRIEFING.md` Update 9). The per-dash to-do list is `D:\FH6\orchestrators\TODO-ALL-DASHES.md`.
- **Reviews:** `orch-reviewers` takes requests oldest first, one reviewer at a time.
- **Usage:** the weekly Claude allowance is the tightest limit, then the PC's free RAM. The Project manager sets the pace in the briefing's numbered updates, which every chat follows: on 2026-12-01 one dash ahead per category and one subagent at a time, on 2026-12-08 free Penpot writers drawing boards ahead while more than 2 GB of RAM is free, then, when usage climbed too fast, a hold until 2026-12-09 13:00 UTC (update 7: boards ahead paused; only dashes in build and boards already with the reviewers go on, with one Sonnet subagent at most). The pace changes with usage, so it lives in the briefing, not on this page.

## The sidebar

In the Claude desktop app on the PC:

- The Project manager is the only pinned chat (TJX: "pinned only"). The orchestrators sit nested under it, because the app refused to move them into the section `Orchestrators`.
- `Assistants to the manager` holds `pm-tracker`, `pm-queue` and `pm-models`, and on 2026-12-08 also the Disk space cleanup chat.
- A dash chat goes in its category's section, `Clusters · Supercar`, `Clusters · Hypercar`, `Clusters · Motorsport`, `Clusters · Retro`, `Clusters · Liquid Glass`, `Clusters · Apple Vision`, `Clusters · Psychedelic`, `Clusters · Sci-Fi` or `Clusters · Abstract`, and moves to `Finished` once merged (CLUSTER_PROMPT.md). The coordinator files a new dash chat when it starts it.
- With the app's auto-archive setting on, a chat is archived when its pull request closes, so a merged dash chat can leave the sidebar before it reaches `Finished`: by 2026-12-08 the `AmgMbuxSupersport`, `AmgMbuxSuperscreen` and `ValkyrieLmp1` chats had been archived. The older `Clusters` section still holds a few chats from before the split, among them the merged `VisionSpatialGlass` chat, which could not be moved because it was archived.

## Tools and assets

- **Penpot:** ten writers, `penpot-1` to `penpot-10` (`docs/design/PENPOT.md`), kept by the tools monitor. Free RAM limits them more than their number does: `pm-queue` says how many may open. On 2026-12-01 the Project manager chose not to start a separate Penpot orchestrator and kept the tools monitor on the writers.
- **ComfyUI and Blender:** on the PC's card only, through `asset-forge` and the local `gpu-lock` lane, one job at a time (TJX, 2026-12-08). The five asset orchestrator chats that ran the categories' cloud jobs stood down and were archived on 2026-12-08. The cloud lane's record, and the unused network volume, are in `docs/cloud-gpu.md`, which opens with the note that closed it.
- **Assets:** a dash's masters, boards, renders and research go under `D:\FH6\dashes\<snake_name>\` (`docs/storage.md`); `asset-forge --masters` writes there, and to the Google Drive folder when the drive is absent. When TJX asked on 2026-12-08 ("i still have all assets dont i"), the Project manager counted: the repo's `assets/`, 1,560 files; the drive, 30 GB, with masters for 54 dashes; the Google Drive masters, 26,987 files (17 GB); and every model the recipes use in the local ComfyUI, with Blender 5.3 installed.

## Older names

- "The coordinator" is still `Documents`: dash threads, the ledger and the chores after a merge. `CATALOG.md` calls it the main project chat and says older files call it the conductor. Since 2026-12-01 TJX's pinned chat is the Project manager; the coordinator keeps its own jobs and takes the Project manager's updates like every chat.
- "The master" or "the programme manager" means the Project manager.
- The first version of this page (2026-12-01) proposed chats named `orch-master`, `orch-queue`, `orch-penpot`, `orch-blender` and `orch-comfyui`. None was started: the Project manager, the coordinator with `pm-queue`, the tools monitor and the PC's card do that work.

## Limits for every orchestrator

- It builds no dash: dash code is the dash thread's, and so is the rework of a merged dash.
- It edits no other chat's branch, and merges only its own (rule 16).
- It answers for nobody, and quotes TJX's words with the date and the chat.
- It deletes nothing (file, branch, worktree, Penpot page, chat) without TJX's yes in its own chat.
- It installs no skill or MCP server; the Project manager does.

## Open questions for TJX

1. A number for "lighter on the gpu" (`REWORK.md`). Until there is one, a rework must measure lower than its own baseline.
2. The Runpod network volume costs about $28 a month and nothing has used it since the lane closed on 2026-12-08: keep it or delete it?
3. Answered on 2026-12-21: rule 13 now lets a helper chat that is finished or replaced be archived on TJX's word, after a check that nothing in it is unsaved. A dash chat is never archived.
