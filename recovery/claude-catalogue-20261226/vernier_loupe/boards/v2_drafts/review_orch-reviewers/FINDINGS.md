# VernierLoupe v2 drafts: board review (orch-reviewers, 2026-12-09)

Two seats, one after the other (Update 10): seat 1 is `hmi-design-director` (hat 3A) and seat 2 is `hmi-ux-lead`, both Sonnet. Findings and yes/no only.

orch-reviewers looked at a 1:1 crop of `v2_cockpit_02` (1200,1515 1440x560). The "5200" reading sits left of the loupe's centre (about 1800–1910, 1740–1780) at about 40 px cap height. That is far smaller than the speed "118" and the gear "4", and nothing inside the glass looks magnified. **Confirmed.**

## Questions

1. **Composition passes the checklist: no.**
   - **Hero: no.** The loupe is the largest piece by area, but it is a dark disc with a thin cyan arc. Gear and speed are the brightest, biggest marks.
   - **Rank at glance:** gear, then speed, then the loupe reading last.
   - **TV5: no.** The speed pill and the gear dome repeat the pilot's parts; only the tape under a lens is new.
   - **Envelopes: yes**, cockpit and hood. On the hood, the loupe and rod sit at the very top of the envelope.
2. **Static print rule: partly.**
   - Gear 17.8:1, speed 12.1:1, loupe reading 7.4:1 (hood 02 4.7:1): yes.
   - Printed tape numerals 2.8:1 (hood 3.2:1): yes. The printed ticks are at p95 0.17.
   - **The cyan ring and the crosshair look identical in both states, and `static` flags them at about 0.56–0.91.** Confirm with an 8-state run (the two-picture run can't separate the shared digits).
   - The tape numerals are clipped by the ring: "0" and "10" on the hood.
3. **Off-centre gear: no**, as the primary cue (seat 2, about 90% sure). It sits about 450 px right of the anchor, outside the gap sightline, so the shift arc and the gear take 2 fixations. An offset of about 300 px would remove the concern.
4. **Hood reads 4 digits:**
   - Seat 1: yes, narrowly (9.4:1 in 03, 4.7:1 in 02; about 25 px at glance).
   - Seat 2: no as a glance read. The digits collide with the ring and the scale labels ("8600" touches the ring; "0" and "100" are clipped).
   - **Both agree the digits overlap the rim.**
   - **Hood layout:** it is the cockpit layout scaled down, not the wider, lower, frameless hood brief.
5. **The loupe reading is a study read, not a 150 ms read.** It is about 40 px and sits on top of the tape ticks and the scale; the "5" overlaps the cursor line.
6. **Two rpm readouts:** the loupe shows 5200 (hundreds, with the vernier giving the tens, by design) and the gear side shows "5240 RPM". At glance they disagree. Drop one, or make the glance number match.
7. **Limiter (03):**
   - The fused lilac rod reads as the cue within 1 frame. It is redundant by shape and brightness under CVD: yes.
   - The ring at the limiter is cyan and closed, not red. The red ticks are small and turn olive under protan/deutan, so don't rely on them.
8. **Optics:** NOT ASSESSED for the real glass (code-side). The board shows painted sheen (a radial gradient and thin arcs), with no magnification or edge distortion, so it gives the code nothing measurable to verify against. Draw a ×3 numeral and a tape bent at the rim.
9. **TV lines:** TV1, TV2 (closest to "phone widgets"), TV5 and TV6 are no. TV3 and TV4 are NOT ASSESSED; the lilac rod is a promising signature.

Seat 1's smallest fix: make the loupe the largest lit object, with the magnified reading centred in the glass, and clip the printed numerals inside the ring.