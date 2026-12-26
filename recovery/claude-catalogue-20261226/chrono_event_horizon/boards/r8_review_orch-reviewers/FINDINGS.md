# ChronoEventHorizon board r8: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.
orch-reviewers checked the static figure by arithmetic: #8A8A8A is 138/255, which gives relative luminance 0.254. Confirmed over the cap.

- **(4) The 5 clear of the bead:** **yes.** About 15 px clear at 1:1 (`r8_s04`, 1900,1500 460x260); the glow no longer touches it.
- **(5) MPH and wordmark:** contrast **yes** on the interim rule: MPH 2.6:1 (r7 1.5), wordmark 3.0:1.
  - **No on static:** both are #8A8A8A, 0.254, over the 0.20 cap. `static` lists the wordmark (1223,1597 240x36) and MPH (2552–2640, 1710).
  - Fix: about #7C7C7C (0.20 or below), with the size or weight kept or raised.
- **(2) Dark past the bead on 04:** the reason holds, yes. It is an honest rpm fill.
- **(3) Black underside:** the reason holds, yes. The arcs are live, and `static` lists none of them, so the 0.20 cap does not apply to the 0.22 median.
- **(1) Pink 7/8:** noted (pending TJX: static print rule). On s02: 7 is 2.2:1 and 8 is 2.7:1. On s03: 7 is 3.9:1 and 8 is 1.4:1.
- **Gear:** 20.3–20.4:1. **Speed:** 8.5–8.9:1. Both yes. Nothing else new.
## r9 (orch-reviewers' own re-gate, 2026-12-09)

MPH and the wordmark are #7B7B7B (0.198), under the cap. Glance on `r9_s02`: MPH 2.5:1 and wordmark 2.5:1, **yes** on the interim rule, with no margin. (5) is closed. The pink 7/8 waits on TJX's static print rule.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
