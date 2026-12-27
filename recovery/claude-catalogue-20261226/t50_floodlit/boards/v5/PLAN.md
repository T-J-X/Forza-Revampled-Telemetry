> **Read this first (2026-12-22):** this plan is from before the board. What changed since: one lamp window at 12 o'clock flashes, not two crescents; the streaks are straight and come from far lamps; the needle ends at r 179. The board itself (`gen5.mjs`), `MEASURED.md` and the dash's `RESEARCH.md` are current.

# T50Floodlit round 5: film-grade hardware (plan, 2026-12-22 06:05 UTC)

Why: TJX's bar went up on 12-21 (film stills; "it looks insane realistic compared to what you did").
Plate v3.7 passed on 12-15 but is 20 % lit (film 80 %): its materials were darkened (pod .002, hood .0014)
instead of the exposure. orch-hypercar 12-16 14:50: one bespoke ComfyUI asset is required (no waiver).
Order: board v5 (P1) -> ComfyUI (P3) -> Blender (P4) -> Asset check -> Lead Design stage 4 -> code (P6).

## Read off the photos on 12-22 (refs 01, 02, 06, 07, 08, 09; photo px at 2576 wide)
ref_08 is the driver's view. Pod centre (1281, 684), pod outer radius 198, face radius about 165.
Scale to our dash: x 1.333 (pod 264, R 220). The real binnacle is about 2200 px wide at that scale, our
envelope is 1440, so panes are compressed to about 0.7.
1. BROWS: thick rolled brow wrapped in dark navy-black fine-grain LEATHER (ref_09 shows the grain), one soft
   broad highlight along the crest. It sweeps up and meets the pod near its top (y 510 against pod top 486).
   Ours: a 40 px flat black strip, so the pod reads as a lollipop between two tablets. Biggest silhouette gap.
2. VENTS: under each brow a dark opening about 70 photo px high with 3 thin bright vertical slats. Ours: dots.
3. FRAMES: satin grey bar between vent and screen; a satin aluminium rail under the screens that turns up
   diagonally to the pod's foot on both sides. Ours: none.
4. SWITCHES: outside each screen a bead-blasted aluminium carrier with three black knurled knobs, each with a
   thin white-lit ring at its base and a printed icon on its cap. In every press photo. Ours: none.
5. POD: deep satin-black tube, fine knurl on the lip (top arc), wide conical inner wall.
6. DIAL AT NIGHT (ref_01): the inner wall glows blue in a wide band (strongest right and bottom); the thousand
   marks are RAISED METAL BLOCKS standing off the wall over a printed rail; the sunburst shows about 14 curved
   streaks like a pinwheel; crisp white numerals; hub = dark disc with one bright crescent; needle = long,
   slender, white with a ridge line, small red tip.
   CORRECTED 06:20 (MEASURED.md): 12 streaks, each bending only 3 to 15 deg, so the grain is circular (turned) and about 6 lamps in
   opposite pairs explain it. Check in Cycles with
   `visual-review unwrap` on the first render.
7. My recipe header claimed the real car has no leather. Wrong (brows are leather, dash is blue alcantara). Fix it.

## Design v5
- Keep: R 220 dial at (0,-50), pod 264, scale 137 deg + 271, needle under a gear cap, panes' live content, the
  limiter device passed at R0 (flood warms to amber, red lip, two white-hot crescents <= 42 px, 10 Hz).
- New silhouette: leather brow about 45 px thick from (+-710,-20) up to the pod at about (+-240,-200); slatted vent
  below it; satin bar; screen; satin rail along the bottom turning up to the pod.
- Screens shrink from 420 to about 330 px so a switch carrier with three knurled knobs (about 90 px) fits each end.
  Re-lay the panes' content; gear, speed and power keep their sizes (speed cap 38).
- Suede (the ruling) on the vent cavity roof / hood underside; leather on the brow from ref_09 (ask Lead Design for
  the leather before making it: it departs from the ruling's one material).
- Light, the main change: Blender renders the face, wall, raised blocks and hub with ONLY the hidden lamps lit
  (white, linear) as separate plates; the dash adds them tinted with the live lamp colour (kit has ImagePaint.tint,
  .uv and BlendMode::Add). Groups: main left, main right, the rest. Studio-lit plate stays k0..k2.
- Raised blocks: count follows the car, so an atlas of one block at 72 angles (5 deg), per light group, drawn by uv.
- Real metal values, exposure -3, surround lights (Light::soft at -90/0/90/180, el 30, span*2.2, span*1.3, .30),
  lip/ledge/land/wall edges, a different finish on each neighbour, then cap_highlights(.12,.35), .195 where p95 > .20.
- Brand zone readable at 1:1: the Porsche wordmark is 966 x 70, ours draws 41 x 5 px (reads as a scratch).
- Compact layout 1200 x 540 (orchestrators\scrim\compact\COMPACT-BOX.md): gear cap >= 168, speed >= 84, rest >= 42.
  No API on main on 12-22; draw it on the board and ask orch-scrim how it is registered.
- RESEARCH.md needs the section "Housing in the wheel delete".

## Ask Lead Design (mail\lead-design.md, then send_message)
a) R0 for board v5. b) Does the recreation exemption (numerals <= .75, metal base <= .30, highlights <= .75 by knee,
Face light Real/Dim/Dark) apply to this `inspired` dash? c) leather on the brows (ref_09) as well as the suede.

## Motion (instrument-motion skill, IM1-IM12)
Needle: rest on the limiter peak, no feed-forward 0.15 s after a gear change, never past the data; snap when
dt >= 0.09 s. Lamps land on target. Motion plan goes in SKILLS.md.
