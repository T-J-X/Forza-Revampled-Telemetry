# Synthwave Outrun on 23 December 2026

## Decision requested

Please review the six versions of R4g together. This submission covers the three housing sizes, their exposed seats, emission and CRT stock. The pictures under wall are an assembly check using board graphics. Final live motion, held flashes and clearance for integration are outstanding.

I judge the moulding, the changing strip reflections and the curved inset convincing beside the original cabinet and Toyota photographs. The dark seat remains when the outside housing is hidden. The uninterrupted roll now catches the light around the corners. The surfaces are black moulded plastic and glass. None of the parts should look like the turned metal of the film. The broad return has more variation than the nominal metal example. Please judge that contrast against the cabinet photograph before clearing it.

- [Film, cabinet photographs and native wall](film-photo-wall.png)
- [Native cockpit](wall/cabinet_shift.png) · [Hood](wall/visor_shift.png) · [Compact](wall/small_shift.png)
- [Rim alone](wall/cabinet_rim_shift.png) · [Hood rim](wall/visor_rim_shift.png) · [Compact rim](wall/small_rim_shift.png)
- [3× corners](edges.png) · [5× corners](corners5.png) · [Mask beside ref 06](mask-reference.png)

## Source and custody

The source is 2947587c2c35fc4155bfb279c9c3d04aee58f2a6. [Run 51295139536](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51295139536) passed all nine jobs. The binaries and their hashes are in runinfo.txt. The worktree is on claude/dash-synthwave-outrun-r4. Its new assets remain uncommitted pending independent clearance. Use ready/ASSETS.md with its 38 files and the 30 master records in masters.sha256, relative to the dash's masters directory. set.sha256 covers ready. validate251.log covers both manifests and all six alpha masks. The other copies marked full228, full256, full273 and before289 are historical. The last two include an incomplete run.

The final change moved the four short strip lights for the compact case. The three compact angles tested at 320 samples in trial291 gave 2 percent even area each. The south trial reached 11 percent and was rejected. Nothing about the glass, lamp power or display position changed. Production kept the previous wide and hood masters. See all.log for every measured key. No independent 5K diagnostic from review is included in this submission.

## Film criteria

| Check | Builder assessment and evidence |
|---|---|
| FG1 | Yes. film-photo-wall.png pairs a film detail with ref 16 Crown EMV and ref 01 Out Run cabinet, then the output at native scale. Each daylight key also has its own comparison under film. |
| FG2 | Yes for these dielectrics. Stock stays at capture exposure, the case gains 1.2 stops in linear space, the shoulder runs from 0.12 towards 0.196. Each lamp return stays at the original exposure. There is no exposed metal. |
| FG3 | Yes. probe245.txt records all 12 sampled faces and the occupied middle of the glass. All measured medians exceed 0.002. Black is the light trap, the unlit CRT or the space outside the housing. |
| FG4 | Yes for a changing face. The moulded fascia p95 divided by p5 is 5.31 to 6.11. That exceeds the film's 2.3 to 3.5 example for metal. The reviewer should check the spread against ref 01. See profiles200.log. |
| FG5 | Yes. Housing, bed and faceplate share one rig and scene per cut. All moving content is light inside the tube. There is no floating pointer or solid that needs a travelling shadow. |
| FG6 | Yes. Stipple, wall, rolled lip, black seat, phosphor bed and glass have distinct finishes. The wall uses roughness 0.17 and specular 0.22, the seat 0.27 and 0.18. See corners5.png. |
| FG7 | Yes. profiles200.py follows the curved opening and outside contour one degree at a time. The 36 profiles cover seat, roll and outside on each full view and the seat on each rim. The least bright to dark ratio was 7.17 on the hood outside at key 2. |
| FG8 | Yes. edges.png and corners5.png show continuous rounded cuts. The 18 daylight masks keep identical alpha through the three directions in each set. The magnification shows the original coverage pixels. |
| FG9 | Yes. A single strip-shaped window moves 17.86 to 23.07 px through the blends. stability.log reports 594 checks across 33 positions, three thresholds and six sets. No double image. |
| FG10 | Yes. The brightest opaque pixel was 0.191442, p95 at most 0.029485. The worst measured 32 px and 100 px windows were 0.176171 and 0.066810. Zero opaque values above 0.20. See highlights.log and all.log. |
| FG11 | Yes. Eighteen 16-bit beauty masters and six 16-bit emission masters at twice each dimension go through linear coverage reduction. The six native sheets complete the 30 master records. |
| FG12 | Yes on the staged CRT. The speed and gear lead. No fake dashboard metrics or baked warnings. Judge again on live frames after approval. |

## Asset checks

A1 to A4. All intended parts are present. Compare the rim, curved face and moulding to ref 01 and 16, the physical aperture to ref 06, the phosphor to ref 08 and the graphic character to ref 15 and 19. The geometry is an original CRT concept. Ref 16 governs the recess. The film controls light and depth. Consult the 1× cabinet picture and the 960 by 540 glance views under wall/checks.

A5 to A9. The ABS and P22 masters and their SDXL bases are under masters/r4f. ABS-tiles.txt and P22-tiles.txt record the tile checks. The physical stock is 4096 square with 1024 square bases, seeds 224031 and 224037. The surfaces use the 16-bit relief from the local detail. The mask pairs each store 18 colour values in a 12 by 12 cell. Compare the cropped lamp fields to lamp-check.log. Maximum decoded lamp value is 0.1170203 and the largest split error is half a code. The colour copies have straight alpha. Check their coverage on black and on the visible housing. Every generator, exposure and licence is recorded in ready/ASSETS.md.

A10. static247.txt covers 90 pictures in six groups of 15. Group p95 ranges from 0.012 to 0.059. Isolated common letter strokes and readouts reached 0.996. The additional oklab_zones.py reproduces the 2.0 OKLab distance and 0.002 visibility cut of steady.rs. Every point over 0.20 classified as steady was inside the six predeclared readout regions. The highest steady point outside them was 0.18567. See oklab-zones.log for counts by field, and zones.log for exact RGB equality. Recheck shared digits against the full live sequence. The region experiment alone cannot prove that every stroke changes.

A11 and A12. Check the mask shape and grain against mask-reference.png and the base, relief and 1× stock pictures under r4f. In full171/grating.log the ABS test could find no patch with one clear direction and stopped. That test is inconclusive for ABS. The powder had 3 percent evenly ruled chips against 4 percent for random soft lines. The stock was reused without a new generation.

## Assembly tests

The lowest staged contrast ratios across 24 main views were gear 15.4, speed 8.0, unit 3.9, odometer 5.1, lap 4.7 and driver 4.5. All 144 checks pass their respective thresholds. Every warning comparison reports one changing area of 38 by 24 pixels. The gear stays still on the warning pair. This does not establish the duration, frequency or absence of held-motion flashes in the program.

verified244.log records 596 contacts in twelve poses. The old grid extended beyond a one-pixel guard at 3,644 samples. The new grid has zero such samples. Maximum endpoint error fell from 12.23 to 0.00492 px. The full 320-sample build, thumbnail checks and hashes are available for independent inspection. The dashboard is still outside the shipped OSD.
