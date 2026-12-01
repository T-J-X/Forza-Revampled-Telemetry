# Storage: what lives where (the external drive `D:\FH6`)

TJX, 2026-12-01, in the chat "External drive folder organization": "all folders before like assets move and always use and big renders on the exxternal drive", and "i want an orchestrator for github its first task is to allign everyrhing and decide whats going on the exteral drive". The GitHub orchestrator (`orch-github`) wrote this page. The per-dash folders under `D:\FH6\dashes\` are set up by the chat "Per-dash AGENTS/SKILLS/HISTORY/TASK + FH6 drive".

## The rule (every chat)

1. **Big files that git doesn't track go on `D:\FH6\`**: renders and review sets, 4K masters, reference photos, board exports, ComfyUI and Blender outputs, blind-review packets, bench captures, backups and archives. Render straight there: `cargo run --release -p preview-export -- --cluster <Name> --out D:\FH6\dashes\<snake_name>\renders\<YYYY-MM-DD>_<label>\`, and point `visual-review` at that folder.
2. **`mockups/` holds only the current round** and the product page you serve over loopback. Copy a finished round to `D:` and clear it from `mockups/`.
3. **Cargo targets stay on NVMe:** `CARGO_TARGET_DIR=E:\fh6-targets\<worktree folder>`. Git worktrees stay on `C:` or `E:`. Never put a target or a worktree on `D:`: it is a USB hard disk, slow on small files, and it sleeps or gets unplugged.
4. **Nothing heavy goes on `C:`.** Tell the GitHub orchestrator before `C:` or `E:` falls under 60 GB free.
5. **Check that the drive is there before you write:** `Test-Path D:\FH6\LAYOUT.md`. If it is missing, write to `E:\fh6-scratch\<thread>\` and copy to `D:` once it is back. That fallback is the only use of `E:\fh6-scratch` now.
6. **Log every move** in `D:\FH6\logs\moves.md`: date, source, destination, file count and bytes on both sides, the check (counts and bytes, or SHA-256), and whether the source was removed. A source goes only after its copy is checked and no running chat writes to it. Removing anything that is not a render or a master needs TJX's yes.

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

`D:\FH6\dashes\<snake_name>\masters\` (or `D:\FH6\shared\masters\`) is the masters' working home. The Google Drive folder `G:\My Drive\FH6 WheelDash v2 - 4K Masters\` stays as the off-site mirror: a USB disk can fail, and the Drive copy is the backup. Write to `D:` first, then mirror to Drive when `G:` is mounted.

## Every folder, decided (measured 2026-12-01)

| Folder | Size | Decision |
|---|---|---|
| Repo `assets/` (tracked) | 0.38 GB | **Stays.** Builds, tests and every worktree read it; a junction to a USB disk would break every checkout when the disk sleeps. |
| Repo `mockups/` (git-ignored, in every checkout) | 1.4 GB in the main checkout | **Moves to `D:`**: finished rounds go to `dashes\<snake>\renders\` and the rest to `shared\renders\`. Only the current round stays. |
| `E:\fh6-scratch\<worktree>\` | 2.7 GB | **Moves to `D:`** (into `dashes\<snake>\renders\` or `shared\renders\`); afterwards it is only the fallback of rule 5. |
| Google Drive `4K Masters` | 17 GB | **Mirrored to `D:`**, which becomes the working home; the Drive stays as the backup. |
| `Dash_Tools\ComfyUI_windows_portable\ComfyUI\output` | 0.16 GB | **Moves to `D:`** once asset-forge has copied it into masters; ComfyUI and its models (12.8 GB) **stay** on `C:` (they load from NVMe). |
| `Dash_Tools\bench` | 0.1 GB | **Moves to `D:\FH6\shared\renders\bench\`.** |
| `Dash_Tools` (Blender, ComfyUI, penpot-writers, video-tools, bin, gpu-queue, cloud, dash-chain) | 20 GB | **Stays:** tools and live state. |
| `E:\fh6-targets\<folder>` | 155 GB in 37 folders | **Stays on `E:`.** It is a cache: a target of merged or closed work can be deleted once TJX says yes. |
| Repo `target/` in the main checkout | 2.9 GB | **Cache.** It should be on `E:`; can be deleted once TJX says yes. |
| Worktrees (`fh6-worktrees`, `.claude\worktrees`, `osd-rebuild-wt`, `Dash_Tools\wt`) | 51 GB | **Stay** while in use. Stale ones go on the clean-up list; a dirty one is zipped to `archive\` first. |
| `Documents\FOV and Dash digtal clusters - Copy`, `- Copy (2)`, `FH6_WheelDash_CSharp_Archive_2026-11-20`, `TRELLIS.2.archive` | 3.8 GB | **Copied to `D:\FH6\archive\`;** the sources go only after TJX says yes. |
| Old session scratch with cargo targets (`%LOCALAPPDATA%\Temp\claude\...\scratchpad\lgtree`, `bench-critic`, `ripple-probe`, from 2026-11-27) | 20.9 GB | **Cache;** can be deleted once TJX says yes. |
| `E:\SteamLibrary`, `C:\White HDD NOV`, `%USERPROFILE%\.gemini` | | **TJX's. Never touched.** |
