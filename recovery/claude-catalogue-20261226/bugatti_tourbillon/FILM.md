# The Tourbillon film (SimDash Dev Update 01): where it is

TJX's own Blender film of this dash, made in Codex/ChatGPT. On 2026-12-21 TJX said of these renders: "i exported blender stuff and it looks insane realistic compared to what you did". They are the realism bar for this dash and for every dash with physical hardware.

## The stills to compare against
`renders\2026-12-21_film-r05G\`: six finishes (forged carbon, natural aluminium, black titanium, rose gold, burnt titanium, white ceramic) and the gear train, 1280 x 720, copied from the film with checksums. The same seven are in `D:\FH6\shared\references\film-bar_2026-12-21\` for the other dashes.

## The film itself (do not move or rename any of these)
The film's scripts check their exact folder and stop if it changes, so the film stays where it was made.

| What | Where |
|---|---|
| Newest revision, with its own AGENTS, SKILLS and TASK | `E:\SimDash-r05-Finish\r05F\r05G` |
| Master (ProRes 4444 XQ, 4K at 60, 47 GB) and viewing copies | `E:\SimDash-r05-Finish\r05F\r05G\Final` |
| Verification report | `E:\SimDash-r05-Finish\r05F\r05G\Final\MASTER-VERIFIED-r05G.md` |
| Source frames, plates and gears rendered from our own asset-forge scene | `film\` in this folder (`forge2x`, `frames_4k_60*`, `gears_v4`, `skins_2x`, `edit`) |
| Sound | `audio\` in this folder |
| Earlier revisions | `D:\SimDash-Tourbillon-v004-Q01`, `D:\SimDash-Tourbillon-v005-r05`, `D:\SimDash-Tourbillon-v005-r05-team`, `D:\SimDash-r05-VideoTemp`, `E:\SimDash` |

The film's records name about 6,000 files inside `film\` here, plus `masters\comfyui`. Moving them would break its checks.

## State on 2026-12-21
- r05G is finished and its files are verified.
- Its flashing-light review is still open. The film's own report asks for a dedicated photosensitivity review before any public release.

## What a dash can take from it
The settings and the reasons the renders look real are in the project skills `.claude/skills/film-grade-hardware` (materials, light, lens) and `.claude/skills/instrument-motion` (movement).
