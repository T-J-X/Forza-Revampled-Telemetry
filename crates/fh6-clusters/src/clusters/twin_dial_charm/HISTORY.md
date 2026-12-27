# TwinDialCharm: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-12-09 · TJX asks for more Retro dashes with a G-force charm
TJX, relayed by the desk to the Project Lead: "i would like one of each of these but made much better - maybbe some retro dashes where you can add a charm that moves with the car gfroce", then "b" (add more dashes), and "each dash can have a charm pendant in 3d or 2d if its fitting can be enabled via osd". orch-retro named the dash `TwinDialCharm` and wrote its brief, `D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md`, after TJX's reference `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`. Evidence: `D:\FH6\orchestrators\LEAD-STATE.md` (11:05 to 12:15 UTC entries).

### 2026-12-09 · Catalog row and scaffold
The coordinator added this dash as catalog row 74, build #74, `ClusterTheme` value 73, Retro category shelf 9 (Retro now holds nine), Classic Analog family, target `inspired`, cockpit and hood, with its scaffold module, `spec.md`, `README.md`, these four files, an empty recipe `tools/asset-forge/src/recipes/twin_dial_charm.rs`, a telemetry-matrix row and eight scaffold goldens (cockpit and hood, lavapipe in WSL). Evidence: branch `claude/catalog-row-74`.

### 2026-12-15 · Research and board r2
- Thread "Build TwinDialCharm dash", branch `claude/dash-twin-dial-charm`, draft PR #136.
- `RESEARCH.md` chose a BMW E34 M5 "high" cluster (1989–95) with the Porsche 928 S4 gear field and upshift arrow; the research-scout-lead gate found nine findings, all addressed (commit f9ececd4). `spec.md` holds the frozen inventory F1–F13 and five Retro OSD keys.
- Board r2 on Penpot page `07 · TwinDialCharm` (board `8ec33d86-e388-8030-8009-19c15c8771b1`), export `D:\FH6\dashes\twin_dial_charm\boards\r2_board.png`.
- Self-review: at the 960×540 glance, gear 7.2–8.2:1 and speed 5.8–6.9:1 in all four states of both views; static p95 0.059; the cvd views read by brightness and position. One cold reviewer named "a 1980s–90s BMW cluster" unprompted. Its findings were fixed before the board was sent: 7-segment ghosts too bright (gear 4 read as 8), the speed window clipped "200", a mixed MPH/km/h face and a KM trail, build-up amber too close to the print, quarter gauges upside down, the hood LCD floating, flat faces.
- Sent to orch-retro for R0 and to Lead · Design, with a request for a FIT-LIST row and a centre-notch charm lane.

## 2026-12-16 · R0 passed; board r2.1

- Lead · Design passed board r2 at R0 (2026-12-15). It ruled both departures yes (the lit caution zone, the 928 arrow) and accepted the CentreNotch charm lane on one condition: CH2 must hold at the Full clamp of ±28°.
- Board r2.1 (Penpot `9ebac1f5-b2a4-8051-8009-1ab75c114213`) meets that condition. Every glance zone is 281 px or more from the swept hull, so the dash needs no 18° clamp. r2.1 also fixes the fob's tilt: r2 turned it against its cord, and r2.1 turns it with the cord.
- Carried to code: the RL13 flash audit on the whole-track strobe, with the red-sector fallback.
