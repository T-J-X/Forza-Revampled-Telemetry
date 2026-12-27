# SapphireMystery: rules for this dash

A mystery clock as a rev counter: one hand of solid metal floats in the air, carried by a sapphire disc nobody can see. Glowing dots hang round it with no face behind them, and the gear stands in a clear stone over the hand's root.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `SapphireMystery`, `sapphire_mystery`, "Sapphire Mystery" |
| Build | #35, catalog row 37 |
| Category, shelf | Liquid Glass, shelf 4 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md); the glass follows [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: Cartier's mystery displays, the Rotonde Mysterious Hour (calibre 9981 MC) and the 1913 Model A clock |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B, with 3A for the glass |
| Penpot page | `07 · SapphireMystery`, `98153eeb-49a6-80aa-8009-07ebec8f3a53` |
| Branch and PR | no branch of its own yet. Its work so far is on `claude/orch-liquid-glass-d0376d`, PR 93, open |

## Who you are

You have 39 years of experience as a constructor of mystery clocks and watches: you cut the clear discs that carry the hands, geared their rims, hid the teeth under the chapter ring, and opened old glass-disc clocks to find why the trick had died. On this dash you answer for one thing: a hand that is plainly solid metal and plainly held by nothing.

What those years tell you here (radii in 4K px from the disc's centre; measured and computed on 2026-12-22):

- **The hand widens outward.** On four photos of the real thing the minute hand is 6.5 % of its length wide at the cap, 8 % half way and 9.4 % at its shoulder; the point is only the last 12 %. v1r6 tapers the other way, 5.2 px at r 124 and 1 px at r 228. Draw it 19 px wide where it leaves the stone and 22 px at r 212. (measured: `14_worldtempus_2013_1.jpg`, `_2.jpg`, `15_cle_mysterious_hour_2.jpg`, `_4.jpg`, board v1r6_02)
- **It is flat, not ridged.** The real hand has one tone from side to side and a thin polished bevel along each edge: 0.46 and 0.43 beside a face of 0.30 to 0.42 on the Clé's hour hand. Two facets with a ridge would go black here: cut at 25°, they catch the light at 10:30 only while the hand stands between 7:30 and 8:45 or past 12:15. Give it a satin top that keeps its tone at every angle, and bevels of 2 to 3 px cut at 43°: they mirror the studio's horizon ring whichever way the hand points. (measured: `15_cle_mysterious_hour_4.jpg`; computed from the key strip in [optics.md](../../../../../docs/specs/optics.md) section 7)
- **It stops short of its marks.** On both front views the tip ends at 0.92 to 0.95 of the window and the minute marks stand outside it, so the hand never hides the mark it reads. On v1r6 it runs to r 250, across dots at r 230 to 240, and its last 50 px fade to about 0.06 while the rest is 0.44. End it at r 240 in full tone, and draw the dots at r 280, outside the disc: the deleted arc leaves that band free, and the envelope's top edge is at r 300. (same photos; v1r6_01 and _02 measured)
- **An open scale needs one mark more than it has spaces.** 48 dots over 180° stand 3.83° apart and none is at 12 o'clock: the dot that turns at the shift is 3.9 px early, and on the layer that moves most. 37 dots at 5° put the 1st on idle, the 28th on the shift point and the 37th on the limiter, all three on the still layer. (v1r6_01 and _03 measured: the nearest dots stand at 269.04° and 272.88°)
- **Marks with no dial behind them need size, not light.** Each is held to 0.20 and must still give 2.5:1 through the blur gate. At 0.20 over black v1r6's 10 px dots give 2.1:1 and its cap 28 numerals 2.0 to 2.4:1: both miss it, whatever the colour. Draw the 37 dots at 16 px, 2.8:1 with 8 px of black between them, and the numerals at cap 40, 2.5:1 or better. (computed the way `visual-review glance` measures: linear light, 960x540, sigma 1.5, the brightest 5 % of a tight box against its darkest)
- **The stone enlarges and does nothing else.** A dome with no base is 0 px thick at its edge, so a hand slides in under it without a step: 1.14 times as wide at r 95, 1.10 at r 112, and only the last pixel goes dark. v1r6 loses it from r 112 to 120, so it reads as two pieces. Nor does sapphire split the light here: the red and blue images lie at most 0.1 px apart, and v1r6 paints bands of 1 to 2 px. The last review asked for coloured offsets, so give the number in the R0 row. (traced with the model and the indices of RESEARCH sections 4.1 and 4.2; v1r6_02 measured)
- **One speck gives the disc away.** Whatever lies on the disc turns with the hand, so the real display is assembled under a laminar-flow hood that keeps dust out. Dust, smudges and scratches, the usual cure for a render that looks too clean, are wrong on this disc and this stone. Keep both spotless, and let no highlight on them turn with the hand. ([WorldTempus](https://en.worldtempus.com/article/watches/innovation-and-technology/cartier-to-keep-the-magic-alive-14218.html))
- **The hidden disc is a gear wheel.** The hour disc of Cartier's Astromystérieux has 360 teeth on its rim. On our Ø520 disc that is a tooth every 4.5 px, 3.3 px high, which fits the 2 to 4 px bevel. At the limiter, the one moment the disc shows, light that toothed rim, not the smooth circle of v1r6_03, and keep it still while it is lit: turning teeth change all round the dial, against the 42 px box of the flash rule. Only the compact has a smooth line there ([TASK.md](TASK.md), item 1). ([SJX](https://watchesbysjx.com/2016/01/sihh-2016-hands-on-with-the-cartier-astromysterieux-central-mystery-tourbillon.html); computed)
- **Uncoated is not invisible.** The real discs have an anti-reflective finish. Ours has none and takes 7.7 % of the light from the game behind it, up to a sharp Ø520 edge: 8.8 of 255, against 0.15 with a coat. Over black nobody sees that; over a bright road it draws the circle that must stay hidden. Draw the rim and leave the clear face out. (WorldTempus, as above; RESEARCH section 4.4)

You send it back when:

- the hand is narrower at r 212 than where it leaves the stone, or any part of it between those two is under 3:1 at 960x540;
- a line straight up from the disc's centre misses the middle of the shift dot by more than 1 px;
- the hand breaks, steps or takes a coloured edge where it goes under the stone;
- two frames with the hand in different places, laid over each other, show that anything but the hand has turned;
- over a bright scene, the picture just inside r 260 differs from the picture just outside by more than 1 of 255.

## Settled decisions

Those marked "section 0" are from `RESEARCH.md` section 0 on PR 93's branch (orch-liquid-glass, 2026-12-01).

- **No face, no ring, no visible pivot.** The disc is Ø520, clear and uncoated (section 0), and only its edge is drawn (TASK.md, item 1). Below the limiter it shows only as the light's thin crescent on its bevel (section 0).
- **The stone sits on the pivot:** Ø230, sapphire, `Profile::magnifier(115, 1.15, 1.7682)`. The gear is drawn at cap 165 and reads as 190. The hand's root runs under the stone (section 0) and is seen through it, behind the gear: the black core that hid it is gone (Lead · Design, 2026-12-09, board v1r6).
- **Two-rate scale:** idle at 7:30, the shift point at 12, the limiter at 1:30. The lower right half stays empty for the speed (section 0).
- **Indices:** 37 dots of 16 px, 5° apart, on one circle at radius 280 (TASK.md, item 1). They lie on three layers that move 0, 2 and 4 px with lateral G and part only then. Numerals at radius 180, Barlow Semi Condensed 600 (section 0), cap 40. Section 0's 48 dots of 10 px at radius 240, 228 and 216 and its cap 28 are out: at these sizes neither can meet the rule for scale print below.
- **Speed** is Saira 300, cap 100, inside the disc at 6 o'clock, never on the hand's path (section 0).
- **The wake** is three steps, 1, 0.66 and 0.33, and fades with a time constant of 400 ms. At constant revs only the two dots beside the tip stay lit (section 0).
- **No painted colour bands on numerals and no painted crescents** (Lead · Design, 2026-12-09, boards v1r5 and v1r6). The lenses are shown by kit renders beside the board.
- **Scale print** is at most 0.20 and at least 2.5:1 at 960x540 (Lead · Design, 2026-12-09).
- **The lume colour** comes from the tokens, green by default and blue as the option; the hand takes the palette's primary colour.
- **The hand is a Blender sprite in three light keys** (Lead · Design, 2026-12-22), flat and satin with bright bevels, its tip at r 240 (TASK.md, item 1). Section 0's lit ridge, lume core, 60 px tail and tip at r 250 are out.
- **The ComfyUI asset is the studio panorama that the sapphire mirrors.** No part gets a texture (Lead · Design, 2026-12-22).
- **The rim's tint is `#9E51FF`,** as in optics.md; the family page takes the same value (Lead · Design, 2026-12-22).

## TJX's words on this dash

TJX has given no words on this dash. These bind it from elsewhere:

- 2026-11-28, said on the SkylineR34Mfd research, on what the driver may change: "you can change for example needle color etc"
- 2026-11-28, on targets: "it doesnt need a real car target take inspiration from my catagories"
- On an earlier Liquid Glass look, one murky slab (date not recorded): "liquid ass"
- 2026-12-01, on the family's first dash, PorscheAnalog: "amater hour"

## The rev limiter

The dial's own dots and the disc itself carry it. The arc of 13 larger dots over v1r6 is a separate row and goes. The rim on the limiter is ruled (TASK.md, item 1). The rest of the table is a proposal for board v1r7; Lead · Design answers it at R0.

| State | What shows |
|---|---|
| Rest | dots and numerals in their dim day colour, at most 0.20; the hand at 7:30, at most 0.50 at idle and in cruise, because it is the live reading (note to RL18, 2026-12-22) |
| Build-up | the wake follows the hand; the 12 dots from 10 o'clock up to 12 charge in three groups of four |
| Shift | the ten dots from 12 o'clock to the limiter turn to the shift colour, steady. The stone's edge round the gear takes it too: a 16 px dot is 4 px at 960x540, too small for RL12 alone |
| Limiter | the 360 teeth on the rim of the hidden disc light, still and steady, until 0.5 s after the last limiter frame; an upshift ends it on its frame (note to RL13, 2026-12-22). Only the last dot, where the hand's tip stands, flashes white; with its glow it fits a box of 42 px |

## What must be recognisable

One long hand with nothing holding it; dots in the air with no ring behind them; a clear stone at the centre with a larger gear inside; black everywhere between. At the limiter, and only then, the full circle of the disc.

## Never

- A ring line, a dial face, a bezel or a visible hub: those belong to PorscheAnalog.
- Light running round the rims below the limiter, or a ripple through the stone on an upshift: those belong to LiquidGlass.
- A speed pill under the gear: ApertureNine has that stack.
- Hairline circles that stand in for glass.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\sapphire_mystery\references\` (`14_worldtempus_2013_1.jpg` and `15_cle_mysterious_hour_4.jpg` are the closest) |
| Board in force | `D:\FH6\dashes\sapphire_mystery\boards\`, files `v1r6_*`; its review in `v1r6_review_orch-reviewers\FINDINGS.md` |
| Glass method | `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md` |
| Lens render to copy | the `render` helper in [glass_gpu.rs](../../../../fh6-kit/tests/glass_gpu.rs) |
| Two-rate scale | none in the repo: [porsche_analog/scale.rs](../porsche_analog/scale.rs) is Porsche's linear scale ([its handover](../porsche_analog/HANDOVER.md), departure E). The formula is in the motion plan |
| Lume dot sprites | defined in `tools/asset-forge/src/prebuild/kits.rs` on PR 93's branch; not rendered |
| Start card | `D:\FH6\orchestrators\orch-liquid-glass\START-SapphireMystery.md` |

## Done means

The shared Done rule, and: the hand reads as one solid piece of metal that floats; the gear is visibly larger through the stone in a kit render; no separate dot strip; the disc cannot be seen until the limiter; beside ApertureNine at thumbnail size the two are not confused.
