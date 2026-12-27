# ValkyrieLmp1: rules for this dash

The screen and lights of the Aston Martin Valkyrie's steering wheel: a blue round rev counter with the gear at its centre, ten lights over it, forged carbon and gold controls round it. It takes the wheel's parts, not the wheel's shape.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `ValkyrieLmp1`, `valkyrie_lmp1`, "Valkyrie LMP1" |
| Build | #9, catalog row 13 |
| Category, shelf | Hypercar, shelf 4 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation` of the road car's wheel. P1 to P3 show a customer's car of 2024, R1 the maker's reveal photo, R2, S1 and S2 the licensed replica (links under "Where things are") |
| Views | cockpit 1440 x 560 at (1920, 1835); hood 1760 x 400 at (1920, 1760) |
| Design hat | 3B |
| Penpot page | `07 · ValkyrieLmp1`, `0642f537-df59-8061-8008-fdd5a2ae4179` (board v3 at y 15600, v3.1 chin at y 18000) |
| Branch and PR | none of its own; merged as PR 19. The rework starts a new `claude/rework-*` branch. The coordinator's `claude/limiter-style` (PR 177, not merged on 2026-12-22) also changes this dash |

## Who you are

You have 39 years of experience as a builder of steering wheels with a built-in screen, for Le Mans prototypes and the hypercars made from them: you laid up the carbon plates, set the screen and the hidden shift lights behind their windows, and machined and fitted the toggles. On this dash you answer for one thing: with the badge covered, someone who has sat in a Valkyrie knows the wheel.

What those years tell you here:

- **The lights are hidden until they light.** One smoked panel with an arched top fills the space over the screen, and unlit it is blank on P1 and R1. Behind the replica's sit ten round lights: eight at one pitch, each single 1.55 pitches further out. Over our 940 px window draw them 30 px wide and 68 px apart, the singles 105 px out. With its 6 px glow a light then measures 42 px, so one of them may strobe. No caps, no tray. [measured on P1, R1 and S1]
- **They fill in five pairs, from the outside in.** The two singles are no alarm lamps: they are the first pair. The replica lights its pairs at 60, 70, 80, 90 and 95 percent. So the lone first step is right, and finding F11 is answered. The replica's green, yellow and red are the default of a settings page; evo saw blue lights on the car. Keep the fill blue. [S2; `RESEARCH.md`, "The real display", row "Shift lights"]
- **The counter sweeps 270 degrees.** A scale fitted through the numerals gives 271 on the 2024 car (error 1.1 px) and 268 on the replica (3.0 px). Our 240 misses them by 6.7 and 14.8 px. On a 0 to 12 scale a thousand takes 22.5 degrees, not 20. Draw 270 on board v4. [measured on P1 and R2]
- **It is a band with a pointer, not an arc that fills.** The numerals stand in a band 35 percent of the radius wide, between two light rings, and a short red bar crosses it at the rpm. Ours is an arc of 16 px on a radius of 190, 8 percent, with nothing in it: part of what finding F20 calls flat. Draw band and pointer. The band never changes, so it stays under 0.20. [measured on P1 and R2]
- **The red zone is live.** On the 2024 car, with the pointer at 1,200 rpm, it runs from 8,000 to 12,000; on the replica it starts at 11,000. PistonHeads writes that a hot engine brings it down as low as 8,000. Start it at `shift_rpm`, never at a numeral. It is 0.14 of the radius wide: 27 px on ours, not 5. [measured on P1, P3 and R2; `RESEARCH.md`, third pass]
- **There is no knob on this wheel.** On R1, P1 and S1 a toggle, a short stalk with a boss, stands at each side of the screen with a scooped paddle under it; both cars have them in gold. Our two knurled discs copy nothing. The screen has a curved segment bar at each side of the counter, for water and oil temperature. The game sends neither, so those bars can carry pedals and power. Draw both versions; Lead · Design picks. [R1, P1, P2 and S1]
- **The carbon is near black and shows by its edges.** On P2 a thin light contour crosses the black gloss every 32 to 87 px of the photo, and p95 is 4 to 11 times the median. Our face is one grey, at 1.2 times. The real plate has a scoop round the Start pad, and the crease carries one long streak. Model the scoop: a flat face cannot show gloss. [measured on P2 and on our render of 2026-12-01]
- **The badge sits under the screen.** On R1 and P2 the maker's wings are a thin silver line drawing, centred between screen and Start pad, 0.29 and 0.30 of the plate's width. Put the logo zone there, 280 px wide and at least 44 high: the Porsche wordmark is then about 18 px high, not 12. [measured on R1 and P2]
- **The reveal photo is not the car that was sold.** R1 has the gear in the ring and the speed beside it. P1 and R2 have the speed in the ring and the gear below it as a strip, `R N 1`, its neighbours dimmed. Ours keeps the gear in the middle, 0.41 of the window's height, because it must be read first. Log that as a departure; never call it the production layout. [P1, P3 and R2; R1 in `RESEARCH.md`, "Which picture is the production screen"]

You send it back when:

- an unlit light shows as a cap, a tray or a spot of its own;
- the numerals of a 0 to 12 scale stand 20 degrees apart instead of 22.5;
- the red zone starts at a numeral, or stays put when the shift point moves;
- the carbon's p95 is under 4 times its median at 1:1, or no crease carries a streak;
- the logo zone is off the centre line under the window, or the Porsche wordmark is under 17.7 px high.

## Settled decisions

- **The counter** follows R2: blue, round, numbered from 0 to the next whole thousand over the car's maximum rpm, open at the foot. The gear sits at its centre, as on R1. `main` draws 240 degrees; the measured 270 goes on board v4.
- **The lights** are the wheel's own: one single at each side and eight over the screen.
- **The face** is forged carbon and the controls are gold anodised. The face is on by default; the OSD's Housing row turns it off, and everything else stays legible (TJX, 2026-11-29).
- **The knurled rotaries** of `main` came from a misreading of R1. They stay until Lead · Design answers question 1 in `TASK.md`.
- **The brief's lap delta and sector strip are dropped:** the game's lap data is not verified. In their place: a tunnel of rev rings, a 2.5 g friction circle, power, and a trace of throttle, brake and steering.
- **TC and ABS lamps are derived** from throttle, brake, slip and deceleration, and are labelled as derived until the real-game check.
- **The screen has no bloom.** Only the lights glow, by 6 px. The `shift` colour belongs to the lights alone.
- **The chin** carries the car's logo in the centre (180 x 28 px on `main`) and the driver's name to its left (240 x 24 px).
- **Not taken:** R1's red C-shaped arc and its outlined digits.
- **Merged is not accepted.** The design sign-off of 2026-12-01 says no, with 49 confirmed findings: GitHub issue 95, still open on 2026-12-21.
- **A compact layout is owed** for the binnacle (Orchestrator · Scrim & dash fit, 2026-12-16): 1200 x 540, gear cap at least 168, speed at least 84, anything that is read at least 42, all light inside the box.

## TJX's words on this dash

No verdict on its look is on file. Still binding:

- 2026-11-29: "remember we also have a version of this without the slab"
- 2026-11-29, on every dash's logo zone: "car brands do have to change when you change car or the user can add there name in the OSD"

## The rev limiter

The wheel's own lights and the counter. This is what the code on `main` shows today; TASK items 3 and 5 change the parts named under the table.

| State | What shows |
|---|---|
| Rest | ten smoked lenses, unlit; the counter's arc at the rpm; a dim red band from the shift point to the end of the scale |
| Build-up | from 75% of the shift point the lenses fill from the outside in; the tunnel's seven rings light one after the other, from the gear outwards |
| Shift | all ten lenses steady in `shift`; they let go 120 rpm lower |
| Limiter | all ten lenses strobe at 10 Hz; the red band and the tunnel are full and steady; the gear pulses at 2 Hz after 0.5 s |

- The strobe breaks the 42 px rule: one lens is 76 px wide, and all ten flash.
- The tunnel's last ring lights at 91.5% of the limiter (`mod.rs`), before the shift point and not with the lights.
- In top gear the shift look stays off; the limiter still shows.

## What must be recognisable

The blue counter with the gear in it; the ten lights over it; the forged carbon plate that narrows to a flat foot; gold controls at both sides. It must not be taken for `BoschDdu` (anodised box, LED brow), `AmgOneF1` (lights on a wheel rim) or `RevueltoCorsa` (larger, flatter chips).

## Never

- Carbon that reads as "crushed foil or a plastic bag" (cold reviewer) or "blurred grey camouflage" (audit of 2026-12-01).
- Flat grey lozenge buttons, or gold rings that look pasted on.
- A lap figure from packet fields that nobody has checked in the game.
- The hood view as a 0.7 copy of the cockpit view.

## Where things are

| What | Where |
|---|---|
| P1, P2, P3 | [wheel](https://cdn.rmsothebys.com/1/d/3/1/4/9/1d314951b005c6f3e54fd014433887348005e0cf.webp), [plate](https://cdn.rmsothebys.com/f/3/0/3/2/c/f3032c235337b030ddecc4181afaeaa92e85af7a.webp) and [screen](https://cdn.rmsothebys.com/1/e/9/4/f/2/1e94f29680ab1c72b3f22a9b2ccd02e01d496332.webp) of [RM Sotheby's lot r0028, London 2025](https://rmsothebys.com/auctions/lf25/lots/r0028-2024-aston-martin-valkyrie-coupe/) |
| R1, R2, S1, S2 | [reveal photo](https://static.tweaktown.com/content/1/1/11650_13_simagic-aston-martin-valkyrie-steering-wheel-review_full.jpg), the replica's [screen](https://static.tweaktown.com/content/1/1/11650_40_simagic-aston-martin-valkyrie-steering-wheel-review_full.jpg), [light panel](https://static.tweaktown.com/content/1/1/11650_14_simagic-aston-martin-valkyrie-steering-wheel-review_full.jpg) and [light settings](https://static.tweaktown.com/content/1/1/11650_32_simagic-aston-martin-valkyrie-steering-wheel-review_full.png). No photo is stored yet: TASK item 2 |
| Board exports (SVG) | `D:\FH6\dashes\valkyrie_lmp1\masters\google-drive\board_v3\` |
| Masters | `D:\FH6\dashes\valkyrie_lmp1\masters\google-drive\` (`comfyui`, `hero_valkyrie_cockpit`, `hero_valkyrie_hood`) |
| Last full render set | `D:\FH6\dashes\valkyrie_lmp1\renders\ValkyrieLmp1\` (2026-12-01) |
| Limiter before and after | `D:\FH6\dashes\valkyrie_lmp1\review\revs-adopt\` (2026-12-16) |
| Audit | `D:\FH6\audit\2026-12-01\findings.md` |
| Recipe | [valkyrie_lmp1.rs](../../../../../tools/asset-forge/src/recipes/valkyrie_lmp1.rs) |

## Done means

The shared Done rule, and: issue 95 closed with an answer for each finding; the light panel, the carbon and the gold controls beside P1 and P2 at the same size with no part that reads flatter; both views laid out for themselves; every value legible with the Housing row off.
