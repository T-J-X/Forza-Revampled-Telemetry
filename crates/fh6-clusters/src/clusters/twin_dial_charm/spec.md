# Twin Dial Charm (`TwinDialCharm`): brief

Copied from [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#briefs) (catalog row 74) when the row was added on 2026-12-09. The catalog stays the source of truth: where this copy and the catalog differ, the catalog wins, and the thread's web search comes first ([Rules for every dash](../../../../../program/phases/07-cluster-factory/CATALOG.md#rules-for-every-dash)).

- **Category:** Retro · **Target:** `inspired` · **Kind:** new · **View:** cockpit+hood
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md), hero frames [docs/design/heroes/classic-analog/](../../../../../docs/design/heroes/classic-analog/)

**Retro twin round gauges with a G-force charm** (TJX, 2026-12-09: "add more dashes"; requested through orch-retro and the Project Lead). Retro twin round gauges (tach and speed) after TJX's 2026-12-09 reference, with a centre page that switches between nav (our own driven trail; FH6 sends no map) and menu, side fuel and temperature arcs, the dash's own period shift lamp, and the first G-force charm pendant hanging over the dash.

- **Reference:** TJX's image of 2026-12-09, `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`. The orch-retro brief (`D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md`) reads it as speed on the left and tach on the right, and asks for a period-correct instrument much better than the reference: a chosen era, real hardware (cowls, glass, print), and a skeleton distinct from the other Retro dashes.
- **Nav page:** drawn only from the car's own driven trail (world position, `fh6_core::trail`); the game sends no map.
- **Fuel and temperature arcs:** what drives them is open. CATALOG.md's telemetry honesty line lists fuel as unverified, and no engine temperature is verified in the packet; step 1 settles each from the real packet (AGENTS.md rule 1) or derives it, and the handover says which.
- **Shift lamp:** the dash's own period device, never a generic pod row.
- **Charm:** the shared G-force charm pendant (OSD toggle), first shipped here; it swings on a spring from the packet's lateral and longitudinal acceleration. The shared charm is designed by Lead · Design and coded by the coordinator; this dash designs how it hangs (anchor, length, clearance, what it must never cover, rest pose, damping, limits).
- **Retro wish and keys:** realistic period hardware by default, with OSD keys for at least the needle colour, and the backlight and dial face colour where the dash has them (CATALOG.md, "Retro wish"); listed here, in `mod.rs` and in `HANDOVER.md` when the dash is built.
- **Tell it apart:** `HakosukaS20` and `AmgMbuxClassic` also draw two large round dials; at thumbnail size this dash must not be mistaken for either.
