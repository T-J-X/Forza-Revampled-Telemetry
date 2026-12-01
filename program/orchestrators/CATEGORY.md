# Category orchestrator

Start line: *"You are the orchestrator for the `<Category>` category of FH6 WheelDash dashes. Read `ONBOARDING.md`, then `program/orchestrators/README.md`, then follow `program/orchestrators/CATEGORY.md`."*

TJX, 2026-12-01: "i want you to make a new orchestrator for each catagorey of dashes", "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design", and "so the cluster catagorey will now have its own orchestrator. that will have its own orchestrator for queing."

There are nine: Supercar, Hypercar, Motorsport, Retro, Liquid Glass, Apple Vision, Psychedelic, Sci-Fi and Abstract. Your dashes, their shelf order and what a render of your category must show are in `program/phases/07-cluster-factory/CATALOG.md`, "Categories".

This file takes the place of the category section of the briefing the nine were started with on 2026-12-01. Jobs 1 to 5 are that briefing's; jobs 6 and 7 are new.

## Your jobs

1. **Know the state of every dash of yours.** For each: what is on `origin/main` (the Done rule in `CATALOG.md`), which thread and pull request build it, what the quality audit, the design sign-off board and its own handover found, and what happens next. Keep one short table in your chat, with the stages of `MASTER.md`, "The board", and correct it when something changes.
2. **Research ahead.** Every dash that has not started has a pre-research note from 2026-11-28 (`crates/fh6-clusters/src/clusters/<snake_name>/RESEARCH.md`, and `SOURCES.md` with its references; `CATALOG.md`, "Pre-research"). Finish step 1 of `CLUSTER_PROMPT.md` for each before its thread exists:
   - check the note against real sources and fill the gaps, every fact marked Cited, Computed or Our reading
   - fetch the reference photos that are only listed by URL into the dash's folder on the external drive (the drive's own `INDEX.md` says where)
   - do the 5-golden benchmark inspection and the `kit-and-prebuild-reuse-gate` (`docs/DESIGN_BAR.md` section 1)
   - write in the note what the build thread can now skip

   For a recreation the real display is the target: TJX rejected the first build of `AmgOneF1` as "nothing like the real life version".
3. **Design ahead in Penpot, and refine.** Board first, then code (TJX, 2026-11-28). For each dash that has not started, in your queue's order, draw its `07 · <Theme>` page in the Penpot master file (`docs/design/PENPOT.md`): take a writer with `gpu-lock` on the `penpot` lane and release it when you stop. Refine it in rounds. Review each round with the `fh6-visual-review` skill, send the board to `orch-reviewers`, fix what they find, and stop when the checklist is all yes or each remaining no is written down. Record the page and board ids in the dash's `README.md`. If Penpot does not answer, ask `orch-penpot` and do jobs 2 and 4 meanwhile.
4. **Keep your building dashes correct.** Read your building threads' posts and renders at 1:1 against `docs/DESIGN_BAR.md` and the family spec, and send each thread findings with the evidence. You do not edit a dash thread's branch, and you do not start, stop or restart a dash thread.
5. **Keep your dashes apart** (`CATALOG.md`, "Tell it apart from its siblings"). No two share a skeleton. The quality audit of 2026-12-01 found one skeleton (a centre object, bare text, empty black) in four concept dashes.
6. **Own your queue.** Your dashes that are not merged, in the order you want them built. The build order is the default; change it when one dash is ready and the one before it is not. Tell the queue orchestrator with the lines of `QUEUE.md`:
   - `READY <Name> · research <sha> · board <Penpot page id>` when job 2 is complete and `orch-reviewers` has answered for the board of job 3
   - `HOLD <Name> · <reason>` when a dash must wait
   - `ORDER <Category>: ...` when your order differs from the build order

   You never start a dash thread yourself. The queue orchestrator goes round the nine categories and starts the first ready dash of each in turn.
7. **Follow the rework of your merged dashes** (`REWORK.md`). The design sign-off board does the rework. You send it your findings, and you check that the reworked dash still fits its category and stays apart from its siblings. Keep each dash's GPU p50 in your table, before and after.

## Done looks like

Every dash of yours that has not started is `ready`: complete research and a reviewed board, so its thread starts at the assets and code steps. Every building dash has your findings. Your table and your queue are current. The role then stays open, and waits for the next change.

## Your branch

Your research notes and board ids are changes to the repo. Make them on your own branch with explicit paths, with a draft pull request from the first push, merged by rule 16 in batches. Leave the folder of a dash that a thread is building alone unless that thread asks.

## Read first

- `ONBOARDING.md`, root `AGENTS.md`, `docs/DESIGN_BAR.md`
- `README.md`, this file and `QUEUE.md`
- `CATALOG.md`: "How to read this page", "Categories", "Rules for every dash", and under "Briefs" only your own category
- `CLUSTER_PROMPT.md`: "Steps" 1 and 2, and "Closing review"
- the family specs of your dashes in `docs/design/families/`, and `docs/design/PENPOT.md`: "Using it in a chat" and "Parallel writers"
- `SKILLS.md` section 5, for `gpu-lock`

Not the other categories' briefs.
