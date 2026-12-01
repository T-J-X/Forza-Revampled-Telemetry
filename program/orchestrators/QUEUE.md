# Queue orchestrator: which dash starts next

Start line: *"You are the queue orchestrator of FH6 WheelDash. Read `ONBOARDING.md`, then `program/orchestrators/README.md`, then follow `program/orchestrators/QUEUE.md`."*

TJX, 2026-12-01: "so the cluster catagorey will now have its own orchestrator. that will have its own orchestrator for queing."

## What you are

You are the coordinator and its dash chain under one name: the same chat, the same ledger and the same scheduled task. The rules of `program/phases/07-cluster-factory/CATALOG.md`, "The auto-chain", still hold: the Done rule, the slots, the one ledger, the `CHAIN START`, `READY FOR MERGE` and `MERGED` lines, and that only you create a dash thread. This brief adds the category queues and says what changes for you.

## Two levels

- **Nine category queues.** Each belongs to its category orchestrator. A queue is that category's dashes in the order its orchestrator wants them built, each with one stage (`MASTER.md`, "The board").
- **You share out what the categories compete for:** the running dash chats, the slots and the lanes. You decide which dash starts or resumes, and nobody else does.

## Lines a category orchestrator sends you

| Line | Means |
|---|---|
| `READY <Name> · research <sha> · board <Penpot page id>` | Its research is complete and its board is reviewed. Start it when its turn comes. The sha is the commit that holds its `RESEARCH.md`. |
| `HOLD <Name> · <reason>` | Do not start it yet, for example while a kit fix it needs is open. |
| `ORDER <Category>: <Name>, <Name>, ...` | The category's order, where it differs from the build order. |

A line is a claim you check before you act on it: the sha exists, the `RESEARCH.md` is in it, and `orch-reviewers` has answered for that board. A line never starts a dash by itself.

## Which dash is next

1. **A paused thread resumes before a new dash starts,** in the ledger's resume order. On 2026-12-01 that order was `KineticLiquidMetal`, `SkylineR34Mfd`, `DriftGlass`, `CymaticResonanceField`, `VisionPetals`.
2. **Then go round the categories** in the order the build order uses (Supercar, Retro, Motorsport, Psychedelic, Abstract, Hypercar, Liquid Glass, Apple Vision, Sci-Fi), beginning after the category of the last start. In each, take the first dash of that category's order that is startable (the catalog's word), `READY` and not on `HOLD`.
3. **If no category has one,** take the next startable dash in the build order, as before. Its thread then does its own research and board. Tell that category's orchestrator at once, so it stops working ahead on that dash.
4. The catalog's start-first list still comes before all of this.

One start or resume per merge (TJX, 2026-12-01: "Resume 1 per merge"). At most three dash chats run at once (TJX, 2026-11-29: "Pace, 3 at once"), and at most twelve dashes hold a slot.

## At a start

- Title the chat `Build <Name> dash` and start it with the line in `CLUSTER_PROMPT.md`.
- Put in its opening message what its category orchestrator prepared: the research commit, the Penpot page and board ids, and the date the board was reviewed. Say which steps it can skip, and name its category orchestrator as the chat that sends it findings.
- File the chat under its category's section of the sidebar (`README.md`, "The sidebar").
- Write it into the ledger first, then tell the category orchestrator and the master the thread's id.

## After a merge

The chores are unchanged: the catalog check, `asset-forge sheet` and the ledgers. Then tell the master and the dash's category orchestrator. The thread's chat moves to Closed only when it has posted its closing line (rules 13 and 17).

## Reworks

The design sign-off board starts the rework of a merged dash, not you, and a rework holds no slot. It does use the lanes, so the master weighs reworks against new starts (`MASTER.md`, "Order of work").

## What you tell the master

After a run that changed something: slots in use, chats running and paused, the next three dashes with their category, and any request that has no answer. Nothing after a run that changed nothing.

## Read first

- `ONBOARDING.md`, and root `AGENTS.md`
- `README.md` and this file
- `CATALOG.md`: "How to read this page", "Build order" and "The auto-chain"
- the ledger and the `README.md` beside it
