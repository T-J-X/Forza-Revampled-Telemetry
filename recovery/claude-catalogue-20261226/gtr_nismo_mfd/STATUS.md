# GtrNismoMfd status (2026-12-22 11:10 UTC)

- **Board:** r6 has R0 PASS (Lead · Design, 08:42 UTC). r6.1 has its seven changes and one more: the light on the carbon face now falls where the car has it, and the red zone there is ticks only. Pictures and checks in `boards\r6_1\`.
- **Carbon face v7:** built, matches ref_01. Its light is measured off the photo and comes as two plates (`carbon_light_face`, `carbon_light_cup`). Next: Asset check, tile and light together.
- **Hardware (rings, cup, hub, MFD frame, brand plate):** one Blender scene, recipe on the branch. The look test waits in the graphics-card queue; the masters follow it.
- **After both checks:** the plates go to Lead · Design (stage 4) with the picture of the changes, then the dash code starts.
- **Branch:** `claude/dash-gtr-nismo-mfd-df812a`, draft PR T-J-X/Forza-Revampled-Telemetry#169. Tests and tools come from GitHub (`check.yml`).
