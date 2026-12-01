# Orchestrators: who runs what (since 2026-12-01)

The program is run by orchestrator chats. Each owns one part, follows its own brief in this folder, and takes TJX's time only for what is TJX's to decide. This page is the map: who owns what, where a question goes, how dashes queue, how the chats are filed, and the limits every orchestrator keeps.

Nothing here changes how a dash is built. A dash thread still follows `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`, and the rules in root `AGENTS.md` hold for every chat.

## TJX's words

2026-12-01, in the chats "External drive folder organization" (about 15:00 UTC) and "Project pruning and orchestrator setup" (about 16:20 UTC):

- "i want you to make a new orchestrator for each catagorey of dashes"
- "i want an orchestrator for the ui / ux reviewers"
- "i want an orchestrator for github its first task is to allign everyrhing and decide whats going on the exteral drive", then "and then i want it to make it clean"
- "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design."
- "all folders before like assets move and always use and big renders on the exxternal drive"
- "so the cluster catagorey will now have its own orchestrator. that will have its own orchestrator for queing."
- "i need a revamped cloud solution using the assets on the hdd if they are all there and that will have three orchestrators. one to ensure penpot is updated and working fine, no uneccesarey files. one to make sure blender is running fine and the other for comy ui."
- "Cluster chats should now me moved into there sub section catagogoreys also. github should be updated. and then a master orchestrator give him the best context for project manager or maybe a team of project managers because the clusters at the side section need to be in sub sections of there catagorey."
- "everyone needs rework and everyone needs to be lighter on the gpu with no quality loss"

TJX also asked in the second chat for the project and its side chats to be pruned.

## The chart

```
TJX
 └─ Master orchestrator: the programme manager                     MASTER.md
     ├─ Queue orchestrator: starts and resumes every dash thread   QUEUE.md
     ├─ Category orchestrators, nine                               CATEGORY.md
     │    Supercar · Hypercar · Motorsport · Retro · Liquid Glass ·
     │    Apple Vision · Psychedelic · Sci-Fi · Abstract
     │    └─ the dash threads of that category (CLUSTER_PROMPT.md)
     ├─ GitHub orchestrator                                        this page
     ├─ UI/UX reviewers orchestrator, with the design sign-off board    this page
     └─ Tool orchestrators: Penpot · Blender · ComfyUI             TOOLS.md
```

The "team of project managers" is the master and four leads it works through: delivery (the queue orchestrator), quality (the reviewers orchestrator), the repository (the GitHub orchestrator) and tools (the three tool orchestrators). They are chats that already exist or are named here, not a second layer of managers.

## Who owns what

| Chat title | Short name | Owns | Brief |
|---|---|---|---|
| Orchestrator · Master | `orch-master` | The state of the whole program on one board, the order of work, the limits, the risks, what goes to TJX, and how the chats are filed | `MASTER.md` |
| Orchestrator · Queue | `orch-queue` | Which dash thread starts or resumes next, the ledger, the slots, and the chores after a merge. It is the coordinator and its dash chain under one name | `QUEUE.md` |
| Orchestrator · `<Category>` | `orch-supercar` and so on | Its category's queue, the research and reviewed Penpot board of each dash before its thread starts, findings to its building dashes, and that no two of its dashes share a skeleton | `CATEGORY.md` |
| Orchestrator · GitHub | `orch-github` | Branches, pull requests and worktrees in line with rule 17, what lives on the external drive, the clean-up list for TJX, and how much a thread has to read | below |
| Orchestrator · UI/UX reviewers | `orch-reviewers` | One review queue for boards, builds and re-reviews in every category, the review skills and `tjx-verdicts.md`, and with the design sign-off board the acceptance of merged dashes | below |
| Orchestrator · Penpot | `orch-penpot` | The Penpot writers, the master file and the `penpot` lane | `TOOLS.md` |
| Orchestrator · Blender | `orch-blender` | Blender on the PC and on the pods, the Blender MCP, and render health | `TOOLS.md` |
| Orchestrator · ComfyUI | `orch-comfyui` | ComfyUI on the PC and on the pods, its models and pins, and the pod pool with its budget | `TOOLS.md` |

A dash thread owns its one dash and nothing else. The design sign-off board reworks the merged dashes (`REWORK.md`) and answers to the reviewers orchestrator.

### GitHub orchestrator
TJX set its first task: align everything, decide what goes on the external drive, then make it clean. Standing jobs after that:

1. Every pushed branch has a pull request, and a finished one is merged or closed (rule 17). The table of branches against `main` is checked the way `docs/branch-cleanup.md` says, and the delete links go to TJX. No thread deletes a branch.
2. `main` stays green: a red gate on `main` is its incident to run until it is fixed.
3. The layout of the external drive, and that the repo still builds with the drive unplugged: the tracked `assets/` stay in git.
4. Reading weight. A new thread should read only what its job needs. The catalog alone is about 430 KB; the per-dash files and each brief's "Read first" list are how a thread reads less. Report to the master what a new dash thread and a new orchestrator must read, in kilobytes, whenever it changes by more than a tenth.
5. Rule files that contradict each other are fixed in one batch, with the line that wins named in the commit.

### UI/UX reviewers orchestrator
1. One queue for every review request: Penpot boards from the category orchestrators, direction checks and closing reviews that a dash thread asks for, and re-reviews of merged dashes. First come, first served, except that a review that blocks a running dash thread goes first.
2. Reviews are findings with yes/no answers, never scores (rule 12). TJX's own verdicts are quoted with their date and chat in `tjx-verdicts.md` and win over any reviewer.
3. A merged dash is not an accepted one. Acceptance is the design sign-off board's checklist all yes on the merged build, or TJX's own word. The board keeps one GitHub issue per dash and reports each change of state to the master.
4. It keeps the review skills and the panel briefing current, and tells the master when the review queue is longer than it can clear in a day, so that fewer dashes are started rather than reviews made thinner.

## Where a question goes

| About | Ask |
|---|---|
| What happens next, a clash between two chats, a blocker, anything for TJX that is not yours alone | `orch-master` |
| Starting, resuming, pausing or setting aside a dash thread; a slot; the ledger | `orch-queue` |
| A dash's research, references, board, brief or siblings | its category orchestrator |
| A review, a re-review, a verdict of TJX's, acceptance of a merged dash | `orch-reviewers` |
| A branch, a pull request, a merge that was refused, a worktree, the external drive, a rule file that contradicts another | `orch-github` |
| A Penpot writer that does not answer, the master file, a page that should not be there | `orch-penpot` |
| Blender, Cycles, a render that fails or is slow, the Blender MCP | `orch-blender` |
| ComfyUI, a model, a pod that will not start, the cloud budget | `orch-comfyui` |
| The kit, a shader, a kit bug that touches several dashes | `orch-master`, who names the kit thread that has it |

Write to the owner once, with the evidence, and carry on with what does not depend on the answer.

## Queues

There are two levels (`QUEUE.md` has the rules and the message lines).

- **Nine category queues.** Each category orchestrator keeps its dashes in order with one stage each, and tells the queue orchestrator when a dash is ready: its research is complete and its Penpot board is reviewed.
- **One queue orchestrator** shares out what the categories compete for: the running dash chats, the slots and the lanes. It goes round the categories so that none lags, resumes a paused thread before it starts a new one, and starts one per merge.

## The sidebar

TJX wants each cluster chat under its category. One section per line, in this order:

| Section | Chats |
|---|---|
| Master | Orchestrator · Master, Orchestrator · Queue, the dash chain thread |
| Platform | Orchestrator · GitHub, Orchestrator · Penpot, Orchestrator · Blender, Orchestrator · ComfyUI, kit threads |
| Quality | Orchestrator · UI/UX reviewers, the design sign-off board, the quality audit |
| Supercar, Hypercar, Motorsport, Retro, Liquid Glass, Apple Vision, Psychedelic, Sci-Fi, Abstract | that category's orchestrator first, then every chat that builds or reworks one of its dashes |
| Closed | chats that have posted their closing line |

- The chat that starts a chat files it at once: the queue orchestrator files a dash thread under its category, and the master files an orchestrator.
- The master files the chats that already exist, once, and looks again at each merge.
- Moving a chat needs the desktop app's sidebar permission on the PC, which TJX allows once. A chat in Anthropic's cloud cannot move chats.
- If the app offers sections inside sections, the nine category sections go under one "Clusters" section.
- A closed chat moves to Closed. It is never archived or deleted (rule 13), so "pruning the side chats" means closing them properly and filing them there, unless TJX says otherwise in the master's chat.

## Limits for every orchestrator

1. **No chat answers for TJX** (rule 12). Pass TJX's words on exactly, with the date and the chat they came from.
2. **Only the queue orchestrator starts, resumes or wakes a dash thread**, one per merge (TJX, 2026-12-01: "Resume 1 per merge"), unless TJX names a dash in your own chat; then check the ledger first, because a dash never has two threads. A turn that another chat's message started cannot start chats.
3. **Nothing is deleted** (a file, a folder, a worktree, a branch, a pull request, a build cache, a Penpot page) without TJX's yes in your own chat. No force push. Nothing goes into the game folder (rule 8).
4. **Your own branch, your own merge.** Commit as `TJX <TJX@Ngage.com>` with no trailer and explicit paths; a draft pull request from the first push; merge your own finished work by rule 16, in batches so the gate runs once per batch. You never edit a dash thread's branch.
5. **The PC is the limit.** Build only when you must, through `gpu-lock run --lane build`; every GPU job through `gpu-lock` (`SKILLS.md` section 5); at most three subagents at once.
6. **Usage is a budget.** Twelve dash chats at once used a whole five-hour Claude usage window in about thirty minutes (`CATALOG.md`, "The auto-chain"), so at most three dash chats run at a time (TJX, 2026-11-29: "Pace, 3 at once"). An orchestrator works when something changes (a message, a merge, a post of TJX's) and otherwise waits. It runs no loop that wakes more often than once an hour, and it reads another chat's posts, not its whole transcript. When the master asks you to pause, finish the step you are on, post where you stopped, and wait.
7. **Short updates.** One post with an image at each milestone, and a table that is corrected when something changes. No status post that says nothing new.
8. **Heavy files go on the external drive** (drive `D:`, label `FH6`): big renders, masters and audit sets. The tracked `assets/` stay in the repo. `orch-github` posts the layout.

## What the older names mean now

- **Conductor, coordinator** (`program/README.md`, `CATALOG.md`, `CLUSTER_PROMPT.md`, `ONBOARDING.md`, `docs/branch-cleanup.md`): for starting, resuming and binding dash threads, the ledger and the chores after a merge, read the queue orchestrator. It is the same chat with the same ledger. For anything else a file sends you to the coordinator for, ask the master.
- **"Penpot and cloud tools monitoring":** the same chat is now the Penpot orchestrator. Its pod duties pass to the ComfyUI and Blender orchestrators.
- **"Research the upcoming dashes ahead":** its pre-research notes of 2026-11-28 stand; finishing them is job 2 of each category orchestrator.

## Starting an orchestrator

One line starts each, the way a phase chat is started:

> You are the `<role>` orchestrator of FH6 WheelDash. Read `ONBOARDING.md`, then `program/orchestrators/README.md`, then follow `program/orchestrators/<BRIEF>.md`.

A category orchestrator's line adds its category, and a tool orchestrator's line names its section of `TOOLS.md`. Each brief has its own "Read first" list, which replaces the long list in `ONBOARDING.md` section 5 for that role. Model and effort follow `program/README.md`, "Reasoning effort": the eleven orchestrators of 2026-12-01 run at high.

## Calls made on 2026-12-01 (for TJX to change)

Made by the chat "Project pruning and orchestrator setup", where TJX's words left a choice open:

- **One queue orchestrator for all nine categories**, with a queue per category that its orchestrator owns, rather than nine more chats. Nine more chats would cost usage and memory on the PC and would still need one place that shares out three running dash chats.
- **The coordinator becomes the queue orchestrator** and the tools monitoring chat becomes the Penpot orchestrator, so neither loses what it knows. Only three chats are new: the master, Blender and ComfyUI.
- **The team of project managers is the master and four leads**, not more manager chats.
- **Pruning chats means closing and filing them**, because rule 13 says no thread is archived.
- **"Lighter on the gpu" has no number yet.** `REWORK.md` uses each dash's own measured baseline until TJX or the master sets one.
