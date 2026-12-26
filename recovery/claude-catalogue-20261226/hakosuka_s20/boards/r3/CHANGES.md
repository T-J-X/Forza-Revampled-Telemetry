# HakosukaS20 board R3 changes (generator: board-generators/hako_board_r3.mjs)

| Finding (R2 review) | Change | Measured |
|---|---|---|
| Tach 30-60 / speedo 80-140 numerals dimmer | Cause: face hood-shadow gradient was drawn over the print. Shadow now sits under it; one print colour #787874, weight 600 | tach 30/40/60 2.4-2.6:1, speedo 120 2.4:1 (even; was 2.4 vs brighter) |
| Needle tips through "40"/"120" | Tip 146 px (ticks end at 140-162, numerals start ~164), tail 18 px (inside hub). Red tell-tale gone | no needle/numeral overlap in 4 crops |
| Cover on "Km/h" / tails across X100 | Trip drum removed (needle swept through it); odometer at cy+70, Km/h at cy+138; tails no longer reach X100/Km/h | clear |
| Rounded slab | Removed; separate near-black cowls per instrument on #000 | no backing panel |
| Static parts > 0.20 | Print/ticks #787874, bands #807000 / #8A1E22, rims and highlights dimmed, face #0A0A0A, face sheen removed | `static` p95 <= 0.20: yes (only live gear digit areas listed, 0.823) |
| Red second hand | Removed | - |
| Limiter wash | Radial warm wash over tach face when rpm >= 7400 (03 only) | visible in 03 |
| Q1 | Option (b): needle plus 5-digit odometer, no speed drum; option (a) and 5th state dropped | - |
| Also | Speedo band segmented 100-240 (ref_13); gear bay shade softened so the half-flap no longer clips the digit; bay sheen removed | gear 14.3:1 (needs 7) |

Not met: labels and numerals at 4.5:1 on the blur gate (glance 960x540, sigma 1.5). Thin print at <= 0.20 luminance blurs to 2.4-2.6:1 (BRAKE 1.7, Km/h 1.9). 4.5:1 needs about 0.24 luminance, which breaks the static cap. Needs a rule call from TJX/orch-reviewers (or lamp labels lit live).
