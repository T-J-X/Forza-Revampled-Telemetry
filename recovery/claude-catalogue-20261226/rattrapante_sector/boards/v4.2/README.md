# RattrapanteSector board v4.2

Build RattrapanteSector dash, 2026-12-22, 19:27 UTC. Board v4.1 (R0 PASS, 16:00 UTC) with two small changes from the direction check; everything else is the same drawing. Geometry, states and rebuild: `..\v4.1\README.md`.

1. **Each mark on the shift counter has a black edge of 1.8 px.** Red on steel was 1.49:1; on the black edge the oldest, dimmest mark is 3.4:1.
2. **`RPM × 1000` is one pixel larger**: cap 16 in the cockpit, 15 on the hood (4.3:1 and 4.4:1 measured through the blur, 4.5 wanted).

Measured against v4.1 (`check\diff_*`): 0.25 % of the cockpit's pixels and 0.26 % of the hood's change by more than dE 3, all of them on the counter and the legend. The two sides at 1:1: `..\v4.1\counter_edge\before_after.png`.

Files: `full_<view>_<state>.png` (3840x2160 over #000000), `crop_<view>_<state>.png` (1:1), seven states of both views, drawn by `..\v4\proto\board4.mjs` from the same pictures as v4.1.

Penpot: page `07 · RattrapanteSector`, the same 14 frames (ids in `..\v4.1\README.md`), refilled and renamed to "board v4.2". The sheets there are still v4.1's.
