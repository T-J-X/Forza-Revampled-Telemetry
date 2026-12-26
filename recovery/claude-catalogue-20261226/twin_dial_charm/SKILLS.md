# TwinDialCharm: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). R and the photos EU, US, ALP and NIGHT are explained in [AGENTS.md](AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r3 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `penpot` MCP on one writer | Everything in item 1 of [TASK.md](TASK.md) in one round, with EU beside the board at the same dial size |
| Textures | `comfyui-hero-textures` | Moulded black ABS grain and film grain: raw material in the prompt, never "gauge" or "dial" |
| Hardware | `film-grade-hardware`, `blender-hero-assets` | The table below, beside EU, ALP and the film still `03-black-titanium-G04621.png` at 1:1: one dark body, a black gap round each opening, an edge light that fades along the rim |
| Code | `rust-best-practices`, `instrument-motion` | One geometry table for cockpit, hood and compact; the dash draws its own dials (see Reuse) |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | `flash` on a held limiter; `glance` for every needle and light colour; `unwrap` on both scales |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-retro |

## Blender plan

Nothing is rendered: `masters\` is empty and the recipe [twin_dial_charm.rs](../../../../../tools/asset-forge/src/recipes/twin_dial_charm.rs) has no body. The rows run from the back to the front. "Seen" is what the 1:1 crops of boards r2 and r2.1 show. The rows marked r3 differ from the passed board and wait for that round. Finishes are proposals.

Render every still part in one `Scene` at its height, with `Rig::hero`, four large `Light::soft` at 30 degrees, exposure down 3 stops and a soft knee from 0.12 to 0.35, so that the hood shades the mask and the mask shades the faces. The heights are worked back from the shadows in EU: the hero key throws 1.28 px for each px of height.

| Part | Material and finish | Light and edge | Texture | Seen on r2.1 | Check at 1:1 |
|---|---|---|---|---|---|
| Second dial under the tachometer face (r3) | black film, 13 px below the main face; carries the gear and the arrow | the cut edge above throws a soft shadow on it, gone after 17 px | fine film grain | a boxed window on the face | the gear stands deeper than the scale |
| Dial faces | black film, `mat::matte`. No print in the plate: the scale changes with each car and the light colour is an option, so code draws it | three lamps behind the film: in code the print is a little brighter near three points, with no halo round each figure | fine film grain | even orange figures with a drawn glow | figures sharp at 3x, brighter near the lamps |
| Stop pin | a black peg on the tachometer face at about 0.64 R, just under the 0 mark (EU, ALP) | its own small shadow | none | missing | seen at 3x |
| Hub discs (r3) | flat black plastic, 66 px wide, 3 px high, by `Part::lathe` with a flat top; the same black as the face | only a shadow round the edge, no window reflection. Baked into the plate: a plain round disc does not show that it turns | none | a 52 px ball with a white oval, over the pointer | the pointer crosses it |
| Mask with its openings (r3) | one moulding of grained black ABS, roughness 0.75, 9 px above the faces | round each opening a dark gap of 11 px, `mat::matte` with `spec` 0, then an edge rounded over 1 to 2 px, slightly lighter than the mask | ComfyUI ABS grain | an even grey ring round each dial | no ring at 3x; the gap is black, the edge is not a line of light |
| Quarter gauges | the same film, disc and pointer as the big dials; a blue block at C, a red one at H and at the empty end of FUEL (EU) | openings in the mask's lower corners, with the same gap | none | bare arcs on black, half outside the hood, no blue or red | they belong to the same moulding |
| Gear without a box, speed window, centre screen | a negative LCD: black, lit in the print's orange. A blank field leaks about 1/37 of a lit digit (NIGHT) | the frame's lip throws a shadow on the glass; no bloom | pixel grid drawn in code | digits peach (`#FFC07A`) like a lamp display | orange segments on black, the blank field just visible, no glow |
| Service lamps and push knobs | unlit coloured lenses; two black push rods, each with a bright metal collar that looks knurled in US (`mat::knurled`) | one small glint on each collar, the only bright metal | none | drawn bars, no knobs | the collars read as metal at 3x |
| Pointers (r3) | orange-red paint on flat plastic, matt; a straight taper from 16 to 6 px; tail 54, tip at 198 px; 5 to 6 px above the face | one sprite for the big and one for the small gauges, lit evenly from all round; the shadow is live | none | flat red wedges under a ball | the bar lies on the disc and shades the figure it crosses |
| Front lens | one clear sheet over dials and mask, matte coat | a wide pale veil over the upper half (EU, US) | none | a single hairline arc | seen when it moves, never a grey veil over the figures |
| Hood | black ABS, matte, a rolled lip and a depth of its own; the outline starts from `Outline::circle_union`; a flat foot added to it takes in the quarter gauges (r3) | a soft edge light along the lip, the inside falling to black behind the mask | the same grain, larger | a flat shape with a printed dot grid and one thin line for a lip | the mask sits inside it, with a shadow from the lip on it |
| Charm | stitched leather fob, steel ring and roundel; or a titanium piston on a ball chain | the shared atlas: 36 yaw by 3 pitch frames of 256 px, masters 1024 px, straight alpha (CHARM-SPEC section 3); Tools · Blender builds it | leather | flat brown tab with a grey disc | stitches and ring read at 96 px high |

`mat::matte` takes no texture, so give the grain to `mat::leather(..).rough(0.75).set("texture", path).set("sheen", 0.0)`. No rig in the library lights from all round: place 12 `Light::soft` every 30 degrees, 50 degrees up, for the pointer sprites. In the FG answers, FG2 has no metal here but the collars, and FG3 names the black.

## Motion plan

No code yet. The charm's numbers are in the shared code; the rest are proposals from RESEARCH, the tokens and [instrument-motion](../../../../../.claude/skills/instrument-motion/SKILL.md). Nobody has timed the real pointer yet: "While you wait" in [TASK.md](TASK.md).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach pointer | rpm | the token `needle` spring (0.070 s, 0.75) with feed-forward, none for 0.15 s after a gear change; it never passes the data; it rests on the 0 mark | one sprite, because a flat matt top looks the same at every turn; if its edge catches the key at 3x, the 8 renders of `instrument-motion`. A live shadow, 7 px wide, away from the light | proposal |
| Tach pointer on the limiter | the bouncing rpm | rests on the peak: a drop under 200 rpm is held 0.1 s, then sinks at 400 rpm/s (`porsche_analog/readout.rs`) | the same sprite | proposal |
| Speed pointer | speed | the same spring without feed-forward, because `Signals` has no speed rate; clamp to 0 to 320 km/h or 0 to 200 mph before the spring, so it rests on its stop pin, below the first mark | sprite, live shadow | proposal |
| Quarter pointers | fuel or boost; tyre temperature or throttle | boost smoothed over 0.10 s as in `porsche_analog`; the others on the token `default` spring (0.237 s, 0.9) | sprite, live shadow | proposal |
| Speed figures | speed in the user's unit | `TabularSpeed`, hysteresis 0.6 | seven segments | proposal |
| Gear figure | gear | whole on its first frame (`Reveal::Instant`), no slide and no growth: an LCD segment cannot move. On the limiter the 2 Hz pulse of `HeroGear::pulse` | seven segments | proposal |
| Caution bars, red zone, arrow | `shift_rpm`, `limiter_rpm` | full on the frame of the crossing, off 120 rpm under with a 25 ms decay, like a bulb | arcs | board |
| Limiter | `on_limiter` | 10 Hz on the last piece of the red sector only, box of 42 px at most, the rest steady; the gear pulses at 2 Hz | arc | item 1 |
| Trail | world position | 120 points in a fixed ring, no allocation; whole pixels, each on or off, so the old end thins out and does not dim | pixels | proposal |
| Charm | lateral and longitudinal G | the shared `Pendulum`: 1.1 Hz, damping 0.30 calm or 0.18 full, stops at 18 or 28 degrees, 6% smaller to 4% larger with braking and power. The 3D fob also turns: 0.15 turn/s for each rad/s of swing, at most 0.5 turn/s, back to the front at damping 0.4 (CHARM-SPEC) | the fob's axis lies along its cord | swing in the shared code on `main` |
| Veil on the lens | lateral G | the shared `VirtualLight`: up to 25 degrees at 1.5 g, critically damped, 0.150 s | one soft gradient | proposal |
| Start-up | race start | none: the needles show live values from the first frame | | decided in RESEARCH 4.4 |

## Reuse

- `common`: `seg7` with `Emission::Matte`, `TabularSpeed`, `HeroGear` for its pulse only, `logo_zone`, `bezel::over_clear`, `VirtualLight`, `charm`, and `needle_dial::DialScale`: its fields are public, so set start 159.5° (clockwise from 3 o'clock) and sweep 221°.
- Not `NeedleDial`: it is fixed at 270°, draws a polished cap over a lume lance, and has none of the three needle rules. RESEARCH section 8 (KPR3) gives it both dials; that is wrong for this cluster.
- `needles.rs` on PaganiHorologerie's branch: a needle that stays inside its span.
- `fh6_core::trail` makes a new list at every read: keep a private ring of 120 points.

## Commands

Run each through its lane (shared rules). `glance` needs none; without `--anchor` its zones are full-frame pixels.

```
cargo run --release -p asset-forge -- --masters twin_dial_charm build --set twin_dial_charm
cargo test -p fh6-clusters twin_dial_charm
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster TwinDialCharm --out D:\FH6\dashes\twin_dial_charm\renders\<date>_<label>
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe glance <frame.png> --zone gear:2350,1858,64,94 --out <folder>
```

## Gaps

- The shared charm code on `main` has no `CentreNotch` lane and no row for this dash (`common/charm.rs` lists 73), so its charm cannot show. Lead · Design ruled both on 2026-12-15; the coordinator takes them after the limiter-style work merges (its mailbox row, 2026-12-22).
- No charm sprites exist and `SPRITES_APPROVED` is false: every charm draws in 2D until a rendered one passes Asset check.
- No shared LCD part: `seg7` draws the figures, but the pixel page, its dark pixels and the leaking blank field are the dash's own.
- No shared dial has a free sweep or a pointer over a flat hub, and `asset-forge` has no grained plastic. Name both in `HANDOVER.md`.
