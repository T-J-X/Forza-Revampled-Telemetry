# Storage: what lives where

TJX, 2026-12-21: "organise this project now. one folder for each cluster and the osd seperate folder". Earlier, on 2026-12-01: "all folders before like assets move and always use and big renders on the exxternal drive". This page is the rule for every chat. `D:\FH6\LAYOUT.md` is a copy of it.

## The four places

| Place | What goes there |
|---|---|
| Git (this repo, on `C:`) | Code, the compressed runtime assets, and each dash's own pages in `crates/fh6-clusters/src/clusters/<snake_name>/`. The OSD's pages are in `crates/fh6-osd/`. |
| `D:\FH6\` (USB disk, volume label `FH6`) | Everything big: one folder per dash, one for the OSD, shared work, the orchestrators' notes and the archive. |
| `C:\FH6\dashes\<snake_name>\` (fast disk) | The big files of a dash that is being worked on now. `D:\FH6\dashes\<snake_name>` is then a link to it, so the `D:` path always works. |
| `C:\fh6-targets\<worktree folder>` | Cargo builds. `D:\fh6-targets` is a link to it. The scheduled task "FH6 prune build caches" clears old ones every 6 hours. |

`E:` holds the pagefile, TJX's games and TJX's Tourbillon film (`E:\SimDash-r05-Finish`). No dash work goes on `E:`.

## The layout of `D:\FH6\`

```
D:\FH6\
  LAYOUT.md  INDEX.md    this page, and one line per dash
  dashes\<snake_name>\   one folder per catalog dash (74)
    AGENTS.md SKILLS.md TASK.md HISTORY.md   copies of the dash's pages in git; git is the original
    POSTS.md             every PNG posted, stages P1 to P6
    research\            research notes, sources, notes\ from other chats
    references\          photos and frames of the real thing
    boards\              Penpot exports
    masters\             4K masters from ComfyUI and Blender, plates included
    renders\             one folder per round: <YYYY-MM-DD>_<label>\
    review\              review packets and findings; plates_<sha>_stage4\ for a plate review
    archive\             what is finished with but kept: old rounds, scratch, logs (pages_2026-12-21\ holds the old pages)
  osd\                   the OSD's own folder, never mixed with a dash's
    batch1\ batch2\ batch3\ boards\ references\ masters\ renders\ revs\ standin\ audit\
    plate-study\ dash-in-wheel-delete\
  shared\                work that belongs to no single dash: kit, fonts, logos, families
    masters\ references\ design\ renders\ scratch\
    references\film-bar_2026-12-21\   stills of TJX's film: the realism bar for hardware
  orchestrators\         briefing, mailboxes, one folder per orchestrator or lead
    signoff\             the design sign-off board, with board\ blind\ blind_keys\ blind-pk7\
  audit\<date>\          quality audits
  archive\               old repo copies, worktree snapshots, retired tools
  logs\moves.md          every move, with counts and checks
  _to-delete-<date>\     proven duplicates that wait for TJX's yes; nothing reads them
```

A new subfolder in a dash's folder is one of the seven above, or it goes inside one of them. `bugatti_tourbillon` also holds TJX's film: `film\`, `film_final\`, `audio\`, `video\` and `skins\` stay where they are, because the film's scripts check their exact place. Its page is `D:\FH6\dashes\bugatti_tourbillon\FILM.md`.

## The rules

1. **Render straight to the dash's folder:** `cargo run --release -p preview-export -- --cluster <Name> --out D:\FH6\dashes\<snake_name>\renders\<YYYY-MM-DD>_<label>\`, and point `visual-review` at that folder.
2. **`mockups/` holds only the current round** and the page you serve over loopback. Clear a finished round once it is on `D:`.
3. **Cargo targets:** `CARGO_TARGET_DIR=C:\fh6-targets\<worktree folder>` (TJX, 2026-12-09: "do it on c for speed"). In WSL: `/mnt/d/fh6-targets/wsl-<name>`, the same folder through the link. A folder that sat idle for 3 days may be pruned and then needs a full rebuild. Worktrees stay on `C:`.
4. **Starting work on a dash:** copy its folder to `C:\FH6\dashes\`, check it by SHA-256, set the `D:` folder aside and link it. **When it merges:** move it back to `D:` the same way.
5. **Keep room:** tell Lead · Efficiency before `C:` falls under 60 GB free.
6. **Check that the disk is there before you write:** `Test-Path D:\FH6\LAYOUT.md`. If it is missing, stop and say so. Masters may go to the Google Drive folder (asset-forge does that by itself); renders, builds and caches never fall back to `E:`.
7. **Copy, check, log.** Check file count and bytes, or SHA-256, and add a row to `D:\FH6\logs\moves.md`: date, who, source, destination, files and bytes on both sides, the check, and what happened to the source. `D:` is one slow disk: one big copy at a time.
8. **Nothing is deleted without TJX's yes.** What is proven to be a duplicate goes to `_to-delete-<date>\` on the same disk, with its row in `moves.md`, and waits there.
9. **Stay in your own folder.** Another chat's notes and folders are read-only for you.

## 4K masters

`D:\FH6\dashes\<snake_name>\masters\` (or `D:\FH6\shared\masters\`) is their home; `asset-forge --masters <snake_name>` writes there. The Google Drive folder `FH6 WheelDash v2 - 4K Masters` is the fallback, and it keeps every master made before 2026-12-01. A master made after that exists only on this disk, and a USB disk can fail: a second copy is a decision for TJX.

## What stays on `C:`

| Folder | Why |
|---|---|
| Repo `assets/` (tracked) | Builds, tests and every worktree read it. |
| Worktrees: `%USERPROFILE%\Documents\fh6-worktrees\` and `<repo>\.claude\worktrees\` | One per chat at work. A finished one goes on TJX's clean-up list; one with uncommitted files is saved first. |
| `%USERPROFILE%\Documents\Dash_Tools\` | Blender, ComfyUI and its models, Penpot writers, `gpu-lock`, the trackers. |
| `%USERPROFILE%\Documents\FH6_WheelDash_test\` | Test builds for TJX; `START-HERE.md` says which one to run. |

Never touched: `E:\SteamLibrary`, `D:\SteamLibrary-from-C`, `D:\White HDD NOV`, TJX's personal folder on `D:`, `%USERPROFILE%\.gemini`, and every Kafka or Tjarvis folder. They are TJX's and not part of this project.
