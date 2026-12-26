# Merge order (the coordinator keeps this file)

Last change: 2026-12-23 02:26 UTC.

## How it works
1. Finish your branch with `origin/main` merged in. GitHub's `check` run must be green on your exact head. If the branch can change a picture, ask for the golden run too: `bash ~/Documents/Dash_Tools/bin/gh-check.sh --goldens` (about 8 minutes, no build here, `docs/goldens.md`). `GOLDENS GREEN <sha>` counts as both runs.
2. Write `ready, <sha>` as a row in `mail\coordinator.md`, with the head whose golden run passed.
3. I check it and put your line into `merge-train\LINE.txt`. **The train does the rest:** it joins the cleared branches with `main`, lets GitHub test exactly that commit, draws the goldens itself (since 13:13), pushes, and writes MERGED to you and to me. You don't push to `main`, and you don't wait in a queue.
4. If the train finds a conflict, it writes to you: merge `main` in, push, and tell me the new head. Conflicts in `docs/PROGRESS.md` it solves itself.
5. Leave your branch alone between `ready` and MERGED. A new commit takes your line out.

Rule 16 of `AGENTS.md` still holds in full.

**A new dash or a changed look also needs a yes on its sheet beside TJX's film render** (Project Lead, 20:10; TJX, 20:08: "keep going, make them all look like the blender renders"). The yes comes from Lead · Design or the Project Lead; how: `D:\FH6\orchestrators\reviewers\film-bar\README.md`. Write it into your `ready` row. Tools, menu and shared code go on as before, and so do the limiter-look branches (PR 222, 231, 240, 242).

**Four Retro branches come in a new way (ZNismoSport, checked 20:02):** SynthwaveOutrun, GtrNismoMfd, HakosukaS20 and ZNismoSport all carry orch-retro's old batch (last commit 10b28616), which `main` does not. If one of them takes the foreign files out in a commit and merges, the next merge of `main` turns pages of the others back to old text, without a conflict. So each of the four makes a new branch from `origin/main` with only its own paths, and I clear only that one. Test: `git merge-base --is-ancestor 10b28616 HEAD` must not end with 0.

## On `main` today
PR 175 (08:07), the stack PR 176, 177, 180 (12:04), PR 187 (11:48 and 12:52), PR 193 with 191 (12:16), PR 194, PR 178, 183 and 200 (all 12:52), PR 208 (13:13), PR 205, 184 and 78 (13:32), PR 202, 179 and 182 (13:54), PR 213, 214 and 217 (14:13), PR 130 (14:27), PR 189 and 221 (cee624a3), PR 220 (15:23), PR 224 (15:39), PR 218 (15:51), PR 230 (16:04), PR 227 with 233 (16:40), PR 225 (17:43), PR 195, 228 and 234 (18:17), PR 249 (18:21), PR 246 (18:51), PR 238 (19:10), PR 251 (19:23), PR 254 and 196 (19:44), PR 257 (20:00), PR 253 (20:11), PR 261 (20:22), the review pages with the film bar (20:27), `claude/tools-blender-early` (20:51), the forged carbon with the new seam step (21:29), PR 192, WindshieldHud's raised placement (21:52), PR 267, the scrim covers (22:24), PR 270 with PR 245, the panorama recipes and the menu's first visit (22:47), PR 273 with PR 222, the review pages and the AMG Supersport's limiter look (23:14), PR 240, the limiter look of the two GT7 dashes (23:42). PR 280, Lead · Design's pages, and PR 276, the third light slot of `gpu-lock` (23:54), PR 231, the limiter look of the five strip dashes (2026-12-23, 00:50). **`main` is 91fe5b30.**

## In the train now
Nobody waits. The last merge was d92c29bb at 02:25 (PR 274, the scrim over a dimmed display). The next `ready` goes in at once.

**Order (Project Lead, 00:18):** PR 231 is through. Now PR 277 (new lettering, changes the pictures of all eleven dashes) and PR 242, whoever is ready first; the other one merges `main` and lets GitHub draw its goldens again.

**Two checks that new branches meet when they merge `main`:**
- After PR 192: a host asks `fh6_clusters::placement` and `binnacle::place` where a dash sits. A branch that calls `Layout::from_config` or `ScrimFit::from_config` in a host turns red (`tests/placement_gate.rs`).
- After PR 270: a recipe makes its panorama with one call. LiquidMorph (`claude/orch-abstract-685073`), ShibuyaChromaticPrisma (`claude/orch-liquid-glass-d0376d`) and VisionPetals (`claude/dash-vision_petals`) are red with it until theirs does; each has a row from Tools · ComfyUI.

## Next
| Branch | Owner | State |
|---|---|---|
| FaradayMandala (PR 25) | its chat | not on b7c9c845: its panel finishes, its housings are rendered again first, then the yes beside the film |
| BugattiTourbillon (PR 135) | its chat | goes first the moment it is ready, whatever else stands here. TJX turned its live look down at 19:52, so its light is worked on first |
| AmgMbuxClassic (PR 145) | its chat | has the yes beside the film (Project Lead, 22:27), with and without the outside frame; its plates are rendered, then goldens and panel |
| PaganiHorologerie | its chat | has the yes beside the film (Project Lead, 23:09, plate v8) |
| T50Floodlit (PR 142) | its chat | has the yes beside the film (22:11) for all but one leather strip, which it renders again (Project Lead, 23:09); then goldens and panel |
| RattrapanteSector | its chat | has the yes beside the film, cockpit and hood (Lead · Design, 23:42); two small things go into the final render |
| WindshieldHud (PR 172) | its chat | PR 192 is on `main`, PR 212 is closed |

The next train with shared code runs on 2026-12-23: `claude/shared-2026-12-23` (PR 243). In it so far: a shift lamp that keeps its own hue (FaradayMandala first), `--steer N` for test pictures (KoenigseggGyro first), the charm's hanging place between two pods with Twin Dial Charm's row, the weight 800 of Jost (RattrapanteSector), the kit's ribbon for roads and trails of light (Lightpainter, PR 278), a stricter panel gate (a dash that closes again needs a new panel), and a clean start of the dash when the menu closes. It goes after PR 277, because its four new pictures have to be drawn on the new lettering.

A dash whose panel is clean never waits for tool or shared code: write `ready` and it goes into the next train.

## Later
- `claude/limiter-look-screen` (PR 242), the same for AmgMbuxSuperscreen: Lead · Design said yes twice (21:55). Its change panel is through (01:10) and its seven findings are fixed; GPU at most 0.496 ms; Lead · Design said yes to its one golden (01:43). The golden draws itself on the PC once 8 GB of memory are free (979f56ce).
- The last of the limiter branches ends its line with `version`; that is PR 242.
- RetroCyber's rework: takes `limiter_style` from part 1, then its closing panel.
