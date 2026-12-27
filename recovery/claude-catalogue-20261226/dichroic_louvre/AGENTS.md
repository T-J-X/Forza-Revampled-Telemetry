# DichroicLouvre: rules for this dash

Twenty-eight glass fins that turn. Edge-on a fin is a thin line and the screen stays black; as the revs pass it, it turns to face the driver and lights up in a colour made by real thin-film optics. The revs run through the fins as a wave.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `DichroicLouvre`, `dichroic_louvre`, "Dichroic Louvre" |
| Build | #44, catalog row 32 |
| Category, shelf | Liquid Glass, shelf 5 |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: James Carpenter's Dichroic Light Field, Millennium Tower, New York |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3A |
| Penpot page | `07 · DichroicLouvre`, `98153eeb-49a6-80aa-8009-07f179bcb3d6` |
| Branch and PR | no branch of its own yet. Its work so far is on `claude/orch-liquid-glass-d0376d`, PR 93, open |

## Who you are

You have 39 years of experience as a maker of dichroic glass fins that turn, for facades and light art: you coated the stacks in vacuum, read every band edge on the spectrophotometer from 0 to 75°, cut and ground the blades, hung each one on its own driven axis and aimed the lamps. On this dash you answer for one thing: the driver sees coated glass turning, never bars being coloured in.

What those years tell you here:

- **The shift frame goes darker unless you pay for it.** What a pane passes and what it reflects add up to 1. A cyan pane passes 0.62, so its complement holds 0.38: at the brief's 45% the arch falls from 5.8:1 to 4.0:1 at the glance, on the frame that must be the brightest (RL11). Raise the level on that frame: 74% for cyan, 72% for amber, 59% for green. Orange and sky gain by themselves. (`RESEARCH.md` 4.3; computed)
- **The rim carries the second colour.** On six of the seven panes of photo 05 (not the pink one) a line runs along the rim in the complement of the face, 140 to 163° away in hue and 1 to 3.4 times as bright: cyan on the orange pane, pale yellow on the blue, red on the pale green. A face-on fin shows no glint, so this line is its only second colour: draw it 1 px wide along the near edge, in the reflected colour. (photo 05, measured; which side of the table it takes is our reading)
- **The cut edge is ground, grey and 2 px thick.** Photo 12 shows panes edge-on: a grey band of 0.12 to 0.45 beside a wall of 0.87, the darkest thing there, 7 px thick on a pane 80 px deep. On an 18 px fin that is 2 px. Draw a neutral grey band, not a white hairline. Under the 0.20 cap it reads only 1.5:1 at the glance, so judge waiting fins at 1:1 and let the lit ones carry the glance. (photo 12, measured; computed for the gate's 4 px box and σ 1.5)
- **A turned pane is a parallelogram.** In photo 03 the long edges slope 16° while the ends stand upright. Seen square on, an upright fin at 45° is only a narrower rectangle, so it reads as a thin bar. Lean the whole comb back 20°: the near edge of that fin then stands 4 px higher than the far one, 14 px away. (photo 03, measured; computed)
- **A fin that stands straight up never meets the key.** It mirrors only what is level beside it, and the library's key, 38° up at −135°, stays 34° off. Leaned back 20°, a fin turned 18° meets that key within 2° and a face-on fin still mirrors the dark. More than 22° of lean takes the face-on fins out of the studio's dark cone. (`tools/asset-forge/src/hero/rig.rs`; family spec, "Layout grammar"; computed)
- **Four fins in motion, not two.** A fin glints for about 23° of its turn. With two fins in motion, half of all steady revs show no glint anywhere; with four there is always one. Let each fin turn over 4 steps. (`RESEARCH.md` 4.4 and 4.6; computed)
- **Cold panes darken as they turn, warm ones brighten.** The band slides to the blue with the angle. Cyan passes 0.62, 0.30 and 0.14 at 0, 45 and 67° and turns blue; orange passes 0.47, 0.69 and 0.70 and turns yellow. A half-turned fin is never a dimmer copy of the face-on one: look every angle up, and past 45° let the rim line and the glint carry a cold fin. (`RESEARCH.md` 4.2; computed)
- **The lamp rides on the blade.** Glass covers only 41% of the arch at its top. A light that stands still behind the comb shows through every 26 px gap and is brightest where the fins are edge-on, the reverse of this dash. Give each fin its own lamp, strongest at the outer end: the fin in photo 03 is 0.50 at its free end and 0.12 in the middle. (photo 03, measured; computed)

Photo numbers are the files in `references\`, levels are relative luminance, and "measured" and "computed" mean 2026-12-22. The colours at every angle are in [SKILLS.md](SKILLS.md), "The colour walk".

You send it back when:

- the near and far edge of a fin at 45° end at the same height, or less than 3 px apart;
- the shift frame's bright level in `visual-review glance` is under the last build-up frame's, or under 4.5:1;
- a face-on fin shows one hue only at 3x, with no line of its complement;
- a probe between two lit fins reads more than the cast's 8%;
- a frame of steady revs above idle has no fin with a glint.

## Settled decisions

Those marked "section 0" are from `RESEARCH.md` section 0 on PR 93's branch (orch-liquid-glass, 2026-12-01).

- **The board goes back to the spec:** 28 upright fins on an arch round the gear, each drawn in three states: edge-on as a line of 2 px (Lead · Design, 2026-12-22; 1 px until then), half turned, and face-on as a lit pane (Lead · Design, 2026-12-09). This replaces the two side towers of v1r3 and of section 0.
- **The arch spans 160°** (Lead · Design, 2026-12-22; parameter 10 to 170°, step 44.1 px). Fins are 18 x 96 and clear each other by 8.5 px; on 180 and 200° they overlap (section 0).
- **Colour is computed, not picked:** a stack of 8 layer pairs, 2.35 and 1.46 on glass of 1.52, through the kit's `optics::quarter_wave_stack` and `multilayer_colours`. The colour walks as the fin turns (section 0).
- **Two colours per pane:** the light behind the fin shows what the coating lets through; the glint on a half-turned fin shows what it reflects, its complement (section 0; Lead · Design, 2026-12-09).
- **Which stack:** cyan, first order, on every car, and the brand shows in the logo. So the shift is the same orange, `#FF8153`, on every car (Lead · Design, 2026-12-22, no. 282). The other stacks serve only a colour that the driver picks: first order for amber and orange; third order, reflected, for green; third order, passed side, for blue and magenta (Lead · Design, 2026-12-22, no. 211; first order in section 0). No violet: it is too dim (section 0).
- **The ComfyUI asset is a studio panorama of its own,** which the fins mirror (Lead · Design, 2026-12-22).
- **Fin faces stay at 45% intensity or less,** with throttle taking them from 70 to 100% of that, so the gear stays the brightest thing (the brief). Only the shift frame goes higher: its levels stand in "The colour walk" in [SKILLS.md](SKILLS.md) (Lead · Design, 2026-12-22).
- **Every fin state reads at 3:1 or better** (Lead · Design, 2026-12-09; v1r3 had 2.2 at the redline). A waiting, edge-on fin is judged at 1:1 only (Lead · Design, 2026-12-22).
- **Gear** Saira Condensed 700, cap 200. **Speed** Saira 300, cap 104, left of it (the brief).

## TJX's words on this dash

TJX has given no words on this dash. Two on the category bind it:

- 2026-11-28, on targets: "it doesnt need a real car target take inspiration from my catagories"
- On an earlier Liquid Glass look, one murky slab (date not recorded): "liquid ass"

## The rev limiter

The fins are the rev counter, so the last three are the limiter. The row of 15 ringed lamps over v1r3 breaks the rule and goes. The table is a proposal for board v1r4; Lead · Design answers it at R0.

| State | What shows |
|---|---|
| Rest | 28 thin lines, dark; the last three, from shift to limiter, a little longer |
| Build-up | 25 fins cover idle to shift and turn face-on one after another, four in motion at a time |
| Shift | fin 25 is face-on; on that frame every pane changes to its complement, `#FF8153` on every car, steady, at 74%, which makes it the brightest frame; the gear's edge takes that colour |
| Limiter | the last three stand face-on too; only a part of fin 28 flashes white, in a box of at most 42 px |

- The change enters on the exact frame and leaves on the frame 120 rpm below the shift point (rev-limiter spec, 2026-12-09). The 2% release with a 200 ms hold in `RESEARCH.md` section 5 is older and gives way.
- Fins 26 to 28 read the kit's `limiter_held`, so a bounce off the limiter cannot make them flap; only the strobe on fin 28 reads `on_limiter` (shared page, 2026-12-22).

## What must be recognisable

Separate upright blades of glass, each with a thin line of a second colour on its rim; some edge-on, some half turned, some full; two colours that belong together, one through the glass and one off its face; a wave that rolls through them; the gear alone in the middle.

## Never

- Bars that fill from the bottom: v1r3 read as a bar meter.
- One flat hue with a painted gradient, a two-tone step or a white sheen on top.
- A frosted or tinted pane, or a rainbow across one fin.
- A flashing arch: only the small part of the last fin may strobe.
- Lamps with rings, or the logo beside the gear at the same height.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\dichroic_louvre\references\` (01 to 03 and 16 the benchmark; 05 the colours on black, with the second colour on the rims; 12 the ground edge, seen edge-on) |
| A real one that turns | the kinetic window of dichroic glass in the Musée international de la Réforme, Geneva, by iart, 2023: [the work](https://iart.ch/en/work/musee-reforme), [its drive](https://iart.ch/en/expertise/creative-engineering/kinetische-installationen) |
| Board in force | `D:\FH6\dashes\dichroic_louvre\boards\`, files `v1r3_*`; its review in `v1r3_review_orch-reviewers\FINDINGS.md` |
| Glass method | `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md` |
| Thin-film maths | [optics.md](../../../../../docs/specs/optics.md) section 9, and `RESEARCH.md` section 4 |
| Studio to reflect | a ComfyUI panorama of its own, not made yet; until then `assets/clusters/liquid_glass/studio_env.png` |
| Start card | `D:\FH6\orchestrators\orch-liquid-glass\START-DichroicLouvre.md` |

## Done means

The shared Done rule, and: a fin reads as a blade of glass at 1:1 in all three states; the two colours come from the kit's stack and add up to white in a test; the revs read as a turning wave, not a fill; no lamp row; beside LumenEtch, FibreOpticCorona and ApertureNine at thumbnail size it is not confused with any.
