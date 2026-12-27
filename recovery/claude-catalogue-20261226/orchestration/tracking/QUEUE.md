# Tracking: request queue

Owner: pm-tracker (Lead · Tracking). TJX, 2026-12-09, through the TJX desk: "make sure tracking and lead efficiency and models also has a queue system".

**How it works**
1. Every request, alert or check that reaches Tracking gets a row here the moment it arrives, before any work on it. Each row has the sender, an owner and a status. Rows are never deleted.
2. Work goes oldest open row first; a priority-category row (Motorsport, Hypercar, Apple Vision, Supercar, in that order) goes ahead of the rest. Every change of state updates the row's status and "Updated" time (UTC).
3. Scheduled checks (ship board, 3070 idle, usage rate, gates on main) are logged as rows too, one per run, with the result in the Note column. Each round starts by reading the open and held rows.

Status: **open**, **doing**, **held** (waits for a named condition), **handed off** (with the owner), **done**, **dropped** (with the reason).

**State now:** on the Project Lead's STOP (about 09:55 UTC), ship-board timer deleted. TJX's own go (12-09 ~12:40 UTC) released the dash web page and this file only. No scheduled rounds until RESUME.

| # | Received (UTC) | From | Kind | Request | Owner | Status | Updated (UTC) | Note |
|---|---|---|---|---|---|---|---|---|
| 1 | 12-09 08:49 | Project Lead | check | Ship board 1 (Done count, lane ETAs, 3070 idle, usage) | Tracking | done | 12-09 08:50 | Done 10 of 73, usage 66%, about 5.7%/h |
| 2 | 12-09 08:50 | Tracking (own) | alarm | Usage over 0.4%/h for 3 h | Project Lead | done | 12-09 08:50 | Sent to the Lead |
| 3 | 12-09 09:55 | Project Lead | control | STOP: delete timers, no work or messages until RESUME | Tracking | done | 12-09 09:55 | Cron 09bf57e7 deleted |
| 4 | 12-09 ~10:00 | TJX desk | request | Tracking queue system, file under tracking/ | Tracking | done | 12-09 ~13:00 | This file; held for TJX's go, then written |
| 5 | 12-09 ~10:20 | TJX desk | request | Dash web page, existing renders (v1) | Tracking | done | 12-09 12:48 | Artifact YT2SjwejtipLApXq2h16vY |
| 6 | 12-09 12:50 | TJX desk | request | Page: first vs latest Penpot board | Tracking | done | 12-09 12:50 | Republished, 59 of 61 have both |
| 7 | 12-09 ~13:00 | TJX desk | request | Page v2: built from origin/main, drive-state animations for every finished dash | Tracking | done | 12-09 13:12 | Rendered 9 dashes (BoschDdu earlier) with preview-export on origin/main f620c378 via gpu-lock; republished v3 |
| 8 | 12-09 ~13:05 | TJX desk | request | Page: Live tab, merged dashes running real time (web-preview, WebGPU) | Tracking | done | 12-09 13:27 | Built from origin/main f620c378 outside the repo; picker, throttle, gears, auto-drive; no brake or cockpit/hood switch in web-preview |
| 9 | 12-10 ~04:40 | TJX desk | request | In-game test list for tonight's build (per shipped dash, OSD, scrim, FOV, seat, defect line) | Tracking | done | 12-10 04:41 | Tab "In-game test list" on the dash page; ticks and notes kept on the device, Copy results button |
| 10 | 12-10 ~05:00 | TJX desk | request | Contact sheet PNG: finished + closest dashes | Tracking | done | 12-10 | dashes_finished_and_closest_2026-12-10.png |
| 11 | 12-15 13:13 | TJX (chat) | request | "track all and make sure you do": tracker rounds every 30 min | Tracking | doing | | cron :13/:43, rounds logged in LOG.md |
