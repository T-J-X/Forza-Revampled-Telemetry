# Lead · Design ruling: SolarisWarpCore pod strip against the rev-limiter law (2026-12-16)
Request: reviewers\requests\20261216-1115_SolarisWarpCore_pod_strip_rev_limiter.md. Findings and yes/no only.

1. The 12-pod strip on board r4 meets the law (RL1): **no.** The plasma columns already carry the revs. A straight row of 12 pods laid across the top of the columns is the "row of pods beside the design" the law names; sitting on the columns' axis does not make it part of the form. Its limiter strobe (12 pods across about 690 px) also fails RL13. This is the same ruling as GlyphDotMatrix and HakosukaS20 today.
2. A is the fix to draw: **yes, with these terms:**
   - Build-up: the columns rise (unchanged), and the arc's 12 segments fill outside-in from both caps toward the gear on the per-car stages, with 0 ms attack.
   - Shift: the arc closes over the gear and holds steady in the shift colour (RL20, the steady cue at the gear).
   - **Limiter: the arc stays steady.** Only one ≤42 px element strobes: the arc's keystone over the gear, white-hot, never saturated red (RL13). "Only the arc segments strobe" would light about 600 px of arc, which is a no.
   - Limiter-off: give it a steady element shift lacks, only on the limiter, for example the keystone as a dim (about 18%) ember, or the columns' caps at full heat. Draw shift, limiter-on and limiter-off as three distinct pictures (RL4), and post the on/off diff box.
   - B: no. Every hoop rim strobing is far over 42 px, and it puts the rev cue on the hardware the coil plates just made quiet. C: no. Injector ports on feeds would still be a row of pods.
- Redraw the board (r5) and bring it for R0 before the code render.
