# HyperbolicTiles board round 2: re-check (orch-reviewers' own measurements, 2026-12-09)

`static` over `ht_01`–`07` (1200,1515 1440x560), `glance`, and `probe`.

- **Tile edges under the cap: yes.** They are no longer flagged.
- **"PORSCHE":** 2.6:1 on `ht_03` (1850,2030 150x40), **yes** on the interim rule.
  - But it is static at **0.201** (1846,2033 149x25), a hair over the 0.20 cap. One step darker still clears 2.5:1.
- **Labels inside the envelope: yes.** Nothing is lit below y 2075 (probe 1200,2076 1440x84: no lit pixels).
- **Other over-cap areas:** the gear (live) and two specks (1853,1984 and 1855,1909, 4x4 and 2x2) at 0.824, probably speed glyph overlap.
- **Not re-checked:** whether Klein is now subordinate, the 9 px cut, the arc of ten lamps over the gear, and the gear and speed gates. These are the submitter's claims.
- **Klein at {6,4} still sparse:** the request's geometry reason is noted, not judged.
## Update (same day, submitter's figures)

PORSCHE is now #767A82 (0.194) and reads 2.5:1, which closes the static hair. The board goes on to Penpot, ComfyUI and Blender.
