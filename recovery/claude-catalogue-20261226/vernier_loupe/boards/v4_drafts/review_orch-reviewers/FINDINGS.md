# VernierLoupe v4 drafts: re-review (orch-reviewers, 2026-12-09)

Seat 1 is `hmi-design-director` (3A, Sonnet). orch-reviewers ran the HMI checks itself, because the gear position, the limiter and the CVD cues are unchanged since seat 2 passed them in v3. Those checks:
- a 1:1 crop of cockpit 02;
- a 2x crop of the gear prism (2140,1790 240x200);
- glance on the mph tape;
- a probe above the hood envelope.

## The v3 findings

- **TV5, the loupe as the only round lens: yes.** The speed is a straight chamfered slab (about 1423–1699, 1833–1974), and the gear a cut-corner octagon. Only the small G lens is still round, which is acceptable.
  - **Prism: partly.** At 2x the "lit facet edge" is a flat grey bar in one corner; the body reads as a dark cut-corner panel, not a sapphire prism. The code's OpticalGlass has to carry it.
- **Optics: yes.** The 1x/×m inset (about 140–900, 140–480) is outside both envelopes, with caps of 28, 70 and 87.6 px. The tick compression is visible. The 3.5% and 7% digit narrowing cannot be seen by eye, so the code can only check it against those numbers.
- **Cruise shift mark:** removed, so closed.
- **Hood crown: yes.** Above y 1540 on hood 03 only a near-black glow remains (max 0.018).
- **Gear 15.6–16.0:1 and speed 10.3–10.7:1: yes.**

## New findings

1. **The mph tape and label are under 2.5:1.**
   - The tape (1430,1920 270x50) is 2.1:1 in 02 (no) and 2.8:1 in 03.
   - The "MPH" label (1605,1895 70x30) is 1.9–2.0:1 (no).
   - Both are thin grey print; raise them to about 0.20 or bolder.
2. **The cyan speed index is static at p95 0.556** (about 1564,1934, 2x22). It is a fixed pointer over a sliding tape, so it is lit in every state: dim it to 0.20 or under, or make it longer and dimmer. The gear stem flag is most likely shared live strokes; settle it in the 8-state run.
3. **The slab at glance** is the nearest thing to a phone widget, a plain rounded rectangle (seat 1).
4. **TV lines:**
   - TV1, TV2 (the slab) and TV6: no.
   - TV3 and TV4: NOT ASSESSED (needs the sequence).
   - TV5: yes.

The two small fixes (the mph print, and the index at 0.20) can go straight into the Penpot final; no further board round is needed for them.