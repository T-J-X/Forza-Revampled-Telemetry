# Storage: what lives where (the external drive `D:\FH6`)

TJX, 2026-12-01, in the chat "External drive folder organization": "all folders before like assets move and always use and big renders on the exxternal drive", and "i want an orchestrator for github its first task is to allign everyrhing and decide whats going on the exteral drive". The GitHub orchestrator (`orch-github`) wrote this page. The per-dash folders under `D:\FH6\dashes\` are set up by the chat "Per-dash AGENTS/SKILLS/HISTORY/TASK + FH6 drive".

## The rule (every chat)

1. **Big files that git doesn't track go on `D:\FH6\`**: renders and review sets, 4K masters, reference photos, board exports, ComfyUI and Blender outputs, blind-review packets, bench captures, backups and archives. Render straight there: `cargo run --release -p preview-export -- --cluster <Name> --out D:\FH6\dashes\<snake_name>\renders\<YYYY-MM-DD>_<label>\`, and point `visual-review` at that folder.
2. **`mockups/` holds only the current round** and the product page you serve over loopback. Copy a finished round to `D:` and clear it from `mockups/`.
3. **Cargo targets go on `C:\fh6-targets` (TJX, 2026-12-09: "do it on c for speed"; on 2026-12-08 they had moved to `D:`):** `CARGO_TARGET_DIR=C:\fh6-targets\<worktree folder>` (WSL: `/mnt/d/fh6-targets/wsl-<name>`, which reaches the same folder through the junction `D:\fh6-targets`). C: is the fast internal disk. The scheduled task "FH6 prune build caches" (`Dash_Tools\disk-tidy\prune-targets.ps1`) runs every 6 hours and prunes old caches there, so a target folder that sat idle may need a full rebuild. Git worktrees stay on `C:` or `E:`, never on `D:`. The project leaves `E:` (Update 5 of `D:\FH6\orchestrators\BRIEFING.md`): old `E:\fh6-targets` folders are deleted by the quality audit chat once their chat has switched.
4. **Nothing heavy goes on `C:`.** Tell the GitHub orchestrator before `C:` or `E:` falls under 60 GB free.
5. **Check that the drive is there before you write:** `Test-Path D:\FH6\LAYOUT.md` (the disk's volume label is `FH6`; check the label, because the letter can change). If it is missing, stop and say so: masters may still go to the Google Drive folder (asset-forge's `--masters` does that by itself), but renders, builds and caches never fall back to `C:` or `E:` (TJX, 2026-12-08). `E:\fh6-scratch` is retired; its contents are in `D:\FH6\shared\scratch\from-e_2026-12-08\`.
6. **Copy, check, log; remove nothing without TJX's yes.** Copy with `robocopy` and check file count and bytes, or SHA-256. Log every copy in `D:\FH6\logs\moves.md`: date, source, destination, files and bytes on both sides, the check, and whether the source was removed. A source is removed only after TJX says yes in the GitHub orchestrator's chat (or your own), its copy is checked, and no running chat reads or writes it. Many `mockups\` folders are links into `E:\fh6-scratch` that live threads still read. Nothing on `D:` is deleted or moved without TJX's yes, and nobody writes into another chat's folder (`audit\`, `board\`, `blind\`).

## Layout

```
D:\FH6\
  LAYOUT.md              this rule and layout (a copy of this page)
  INDEX.md               one line per dash (per-dash thread)
  dashes\<snake_name>\   one folder per catalog dash
    research\            RESEARCH notes, SOURCES, reference photos
    boards\              Penpot board exports
    masters\             4K masters (ComfyUI, Blender), the working home
    renders\             preview-export review sets, one folder per round: <YYYY-MM-DD>_<label>\
    AGENTS.md SKILLS.md HISTORY.md TASK.md   copies of the dash's four files
  shared\                work that belongs to no single dash: OSD, scrim, kit, fonts, logos, bench
    masters\ references\ design\ renders\ scratch\
  audit\<date>\          quality audit findings and renders (quality-audit chat)
  board\ blind\ blind_keys\   design sign-off board, its blind packets and their keys
  orchestrators\<name>\  each orchestrator's notes
  archive\               old repo copies, the C# archive, TRELLIS, zips of stale worktrees taken before removal
  logs\moves.md          the move log
```

## The 4K masters

`D:\FH6\dashes\<snake_name>\masters\` (or `D:\FH6\shared\masters\`) is the masters' home; `asset-forge --masters <snake_name>` writes there. The Google Drive folder `G:\My Drive\FH6 WheelDash v2 - 4K Masters\` is the fallback when the disk is absent, and it keeps its copy of every master made before 2026-12-01 (17 GB, 26,984 files, being copied to `D:` by the per-dash thread into `dashes\<snake>\masters\google-drive\`, `dashes\<snake>\research\references\` and `shared\masters\google-drive\`). A USB disk can fail, so an off-site copy of the new masters on `D:` is a decision for TJX.

## Every folder, decided (measured 2026-12-01)

| Folder | Size | Decision |
|---|---|---|
| Repo `assets/` (tracked) | 0.38 GB | **Stays.** Builds, tests and every worktree read it; a junction to a USB disk would break every checkout when the disk sleeps. |
| Repo `mockups/` (git-ignored, in every checkout) | 1.4 GB in the main checkout | **Copied to `D:`** (finished rounds into `dashes\<snake>\renders\`, the rest into `shared\renders\`); from now on only the current round stays. The old sources go on TJX's yes. |
| `E:\fh6-scratch\<worktree>\` | 2.7 GB | **Copied to `D:`** (`D:\FH6\shared\scratch\from-e_2026-12-08\`, 2026-12-08); retired, no fallback. |
| Google Drive `4K Masters` | 17 GB | **Copied to `D:`**, which becomes the home; the Drive stays as the fallback and keeps its copy. |
| `Dash_Tools\ComfyUI_windows_portable\ComfyUI\output` | 0.16 GB | **Copied to `D:`** once asset-forge has copied it into masters (the source goes on TJX's yes); ComfyUI and its models (12.8 GB) **stay** on `C:` (they load from NVMe). |
| `Dash_Tools\bench` | 0.1 GB | **Copied to `D:\FH6\shared\renders\bench\`;** the source goes on TJX's yes. |
| `Dash_Tools` (Blender, ComfyUI, penpot-writers, video-tools, bin, gpu-queue, cloud, dash-chain) | 20 GB | **Stays:** tools and live state. |
| `E:\fh6-targets\<folder>` | 155 GB in 37 folders | **Moved to `C:\fh6-targets\`** (rule 3, 2026-12-09; it was `D:` on 12-08): new builds go there; the quality audit chat deletes each old folder once its chat has switched. |
| Repo `target/` in the main checkout | 2.9 GB | **Cache.** It belongs in `C:\fh6-targets\`; can be deleted once TJX says yes. |
| Worktrees (`fh6-worktrees`, `.claude\worktrees`, `osd-rebuild-wt`, `Dash_Tools\wt`) | 51 GB | **Stay** while in use. Stale ones go on the clean-up list; a dirty one is zipped to `archive\` first. |
| `Documents\FOV and Dash digtal clusters - Copy`, `- Copy (2)`, `FH6_WheelDash_CSharp_Archive_2026-11-20`, `TRELLIS.2.archive` | 3.8 GB | **Copied to `D:\FH6\archive\`;** the sources go only after TJX says yes. |
| Old session scratch with cargo targets (`%LOCALAPPDATA%\Temp\claude\...\scratchpad\lgtree`, `bench-critic`, `ripple-probe`, from 2026-11-27) | 20.9 GB | **Cache;** can be deleted once TJX says yes. |
| `E:\SteamLibrary`, `C:\White HDD NOV`, `%USERPROFILE%\.gemini` | | **TJX's. Never touched.** |
