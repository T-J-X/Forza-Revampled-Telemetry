# NeuralCyberSynapse: research note

Build #37, catalog row 23, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy from cited equations; inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is the all-optical voltage-imaging map of a spike back-propagating through the dendritic tree of a single CA1 pyramidal neuron**, from Park, Wong-Campos et al., "Dendritic excitations govern back-propagation via a spike-rate accelerometer" (Nature Communications 16, 1333, published 4 Feb 2025, doi 10.1038/s41467-025-55819-9, CC BY-NC-ND 4.0; the bioRxiv v3 is open on PMC; checked 2026-12-01 against Crossref and the published figures), Fig. 1d to 1f and Fig. 2g. It is a real neural imaging display that shows exactly the brief's gesture: a spike leaves the soma and climbs a dendritic tree, frame by frame, on black. It replaces the brief's vaguer "confocal micrographs of Purkinje neurons" as the benchmark, for a physical reason given in B5.

What makes it recognisable (each **Cited**, PMC10312650, Fig. 1 and 2 captions and text):

| # | Feature | Note |
|---|---|---|
| B1 | A grey two-photon structural image of one neuron is the base layer; the voltage signal is overlaid on it as a colour amplitude map. | Fig. 1c, 1d. The structure is always there, dim; only the signal is bright. |
| B2 | Three views of the same spike: an **amplitude map** (peak ΔF per pixel), a **delay map** (when the spike arrived), and a sub-frame interpolation of the wavefront at 25 µs resolution. | Fig. 1d to 1f, SNAPT method. |
| B3 | A **kymograph**: voltage along the apical trunk as a heat map, soma at the top, distal dendrite at the bottom, time across; a spike is a slanted band whose slope is its finite back-propagation velocity. | Fig. 2g. |
| B4 | The back-propagating spike's amplitude **decays exponentially** along the trunk, length constant 255 ± 10 µm (n = 93 spikes). When a dendritic spike (dSpike) fires, a **second zone of amplification** appears distally: distal amplitude is bimodal. | Fig. 2e, 2f, 2h. |
| B5 | dSpikes arise "if and only if the distal dendrites had been depolarized for at least 15 ms prior to arrival of a bAP"; the network acts as a spike-rate accelerometer: a burst after silence penetrates, a steady train fades. | Text after Fig. 3; title. |

Supporting physics for the gesture (each **Cited**):
- Stuart and Sakmann (Nature 367, 1994): action potentials "are initiated first in the axon and then actively propagate back into the dendritic tree" of neocortical pyramidal cells.
- Stuart, Schiller and Sakmann (J Physiol 505, 1997): back-propagation is "decremented" and frequency dependent; half-width grows and rate of rise falls with distance; the peak travels at about 0.5 m/s.
- Larkum, Zhu and Sakmann (Nature 398, 1999): one back-propagating action potential that coincides with distal input "within a time window of several milliseconds" triggers a dendritic calcium spike and a burst (BAC firing); inhibitory distal input can block it.
- **Purkinje cells do not do this.** The Commons figure adapted from Llinás and Sugimori shows that "at increasing distances from the soma the fast spikes are reduced in amplitude and are barely noticeable in the more peripheral recordings". A soma-to-crown spike is therefore pyramidal physics, not Purkinje physics.

**Our reading.** Keep the brief's strictly symmetric planar fan (it reads faster at speed than a real apical tuft), describe it on the board as a stylised apical tree, and drive it with the pyramidal back-propagation behaviour above. The Purkinje confocal image and Cajal's 1899 drawing stay as look references only: glowing single-hue processes on black, the soma brightest, fibres tapering to hairline. The benchmark's heat-map colours are replaced by luminance of the palette primary (section 9, item 6).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: spike amplitude map, delay map and sub-frame wavefront over the 2P structure (Fig. 1d to 1f) | https://media.springernature.com/full/springer-static/image/art%3A10.1038%2Fs41467-025-55819-9/MediaObjects/41467_2025_55819_Fig1_HTML.png (saved 2026-12-01) | https://pmc.ncbi.nlm.nih.gov/articles/PMC10312650/ |
| 2 | Benchmark: kymograph of bAPs with and without a dSpike, soma at top (Fig. 2g), and amplitude profiles (Fig. 2h) | same path, `Fig2_HTML.png` (saved 2026-12-01) | same page, Fig. 2 |
| 3 | Confocal tdTomato Purkinje cells, glowing processes on black (CC BY 4.0) | https://upload.wikimedia.org/wikipedia/commons/6/6e/All_that_glitters_in_the_brain.jpg | https://commons.wikimedia.org/wiki/File:All_that_glitters_in_the_brain.jpg |
| 4 | Cajal 1899, Purkinje (A) and granule (B) cells, pigeon cerebellum (public domain) | https://upload.wikimedia.org/wikipedia/commons/1/15/PurkinjeCell.jpg | https://commons.wikimedia.org/wiki/File:PurkinjeCell.jpg |
| 5 | Somatic vs dendritic spikes in Purkinje dendrites (after Llinás and Sugimori, CC BY-SA 2.5) | https://upload.wikimedia.org/wikipedia/commons/2/29/Purkinje_cell_dendritic_spike.png | https://commons.wikimedia.org/wiki/File:Purkinje_cell_dendritic_spike.png |
| 6 | L5 pyramidal neuron and BAC firing (after Giugliano et al., CC BY-SA 2.0) | https://upload.wikimedia.org/wikipedia/commons/7/7b/L5_pyramidal_neuron_and_BAC_firing.png | https://commons.wikimedia.org/wiki/File:L5_pyramidal_neuron_and_BAC_firing.png |
| 7 | Animated reconstructed Purkinje morphology, NeuroMorpho NMO_00610 (CC BY-SA 3.0) | https://upload.wikimedia.org/wikipedia/commons/e/ea/Purkinje_cell_model.gif | https://commons.wikimedia.org/wiki/File:Purkinje_cell_model.gif |
| 8 | FitzHugh–Nagumo phase plane, a = 0.7, b = 0.8, τ = 12.5 (animated) | https://upload.wikimedia.org/wikipedia/commons/4/45/Fitzhugh-nagumo_b_=_0.8.gif (computed from the file name; PC checks) | https://en.wikipedia.org/wiki/FitzHugh%E2%80%93Nagumo_model |
| 9 | Action potential graph with depolarisation, repolarisation, hyperpolarisation and labelled refractory periods (Fig. 1 and 2) | not known | https://books.lib.uoguelph.ca/human-physiology/chapter/action-potentials/ |
| 10 | Brainbow lead image (Lichtman and Sanes 2008): multicolour neurons, shown as the colour route we do not take | not known | https://en.wikipedia.org/wiki/Brainbow |
| 11 | Equivalent-cylinder dendritic tree diagrams (Fig. 4 and 5) | not known | https://sites.pitt.edu/~phase/bard/bardware/classes/passive2/node14.html |
| 12 | Izhikevich 2003 summary figure of neuron types and parameters | not known | https://www.izhikevich.org/publications/spikes.htm |

Drive `references` folder: https://drive.google.com/drive/folders/1ZP_zA8m5l6jDGq5_xlC_oy-wrhE9fjJq (holds `SOURCES.md`, `FETCHED.md` and rows 3 to 7). Local set with every saved photo, Park Fig. 1 to 3 and five more: `D:\FH6\dashes\neural_cyber_synapse\references\` with its own `SOURCES.md` (section 11).

## 3. How the real thing behaves, with motion notes

Real timings are milliseconds and micrometres; the dash maps them onto rpm and its own springs. Each state below gives the neuron fact and the dash behaviour.

| State | The neuron (source) | The dash (Our reading unless marked) |
|---|---|---|
| Start-up | The rig takes a structural 2P scan before any voltage map (Park, Fig. 1 methods, **Cited**). | Boot ≤ 1 s (TOKENS): the grey tree draws level by level from the soma (5 steps, 150 ms each); gear and speed live from frame 1. Ignition sweep only on the first `race_on` 0 to 1. |
| Idle | Resting potential about −70 mV (Guelph, **Cited**; StatPearls gives about −60 mV). Nothing propagates. | The front rests at the idle position near the trunk base; traces flat; nothing moves (idle is still). |
| Cruise | A steady spike train: repetitive bAPs slowly inactivate dendritic NaV and penetrate less (Park intro, **Cited**). | Front steady; the spike highlight at the front settles to its decayed amplitude e^(−x/λ). |
| Pull to the limiter | Rate acceleration after silence lets the bAP penetrate and trigger dSpikes (Park, **Cited**). The bAP peak broadens and slows with distance (Stuart 1997, **Cited**). | The front climbs root-outward with rpm; the 2-node spike at the front broadens and dims with level (table in section 4). Rising rpm (`rpm_rate` > 0) and throttle held ≥ 150 ms add the distal amplification (dSpike), section 7. |
| Limiter | BAC firing: coincidence of a bAP with distal input gives a long calcium plateau (Larkum 1999, **Cited**). | Boutons strobe 10 Hz at 50% duty; the crown holds a steady plateau; the soma membrane goes 3 px accent, steady (brief). |
| Gear change | After a spike: repolarisation, then a hyperpolarising undershoot below rest (Guelph, **Cited**); absolute then relative refractory period. | The front retreats to the new rpm with an after-hyperpolarisation trail (fibres briefly darker than rest). Vesicle burst 150 ms. A 250 ms refractory lockout stops a second burst on a gear bounce. |
| Braking | Inhibitory distal input "can selectively block" the calcium spike (Larkum 1999, **Cited**). | Brake above 5% removes the distal plateau and amplification at once; trace 2 (warning) rises. |
| Drift, lateral G | none | Light azimuth from felt lateral G (`light` spring), 2 px tree lean (brief), clamped. |
| Reverse, neutral | none | Glyph R or N in the soma; the front still follows rpm. |
| Shut-down, pause | none | The host hides the dash within a frame (AGENTS rule 9); no exit animation. |

Real scale (**Computed**): a bAP at 0.5 m/s crosses 400 µm of apical trunk in 0.8 ms; a squid-axon spike (section 4) lasts about 3 ms above threshold at 6.3 °C. The dash cannot show real time; its front uses the `ribbon` spring (0.070) so the tach never lags.

## 4. The maths and physics

**The catalog row** (Sci-Fi table): a travelling Nagumo front v(x, t) = 1 / (1 + exp((x − ct) / √(2D))), c = √(D/2)(1 − 2a), and Rall's 3/2 law d_parent^(3/2) = Σ d_daughter^(3/2). Its test values check:

| Value | Source | Result |
|---|---|---|
| Front speed, D = 1, a = 0.25 | **Cited** form: Coombes' lecture notes, §3 p. 9, v = 1/(1 + exp[−(x + ct)/√2]), c = ±(2α − 1)/√2 for D = 1 | **Computed** 0.35355. A finite-difference run of u_t = u_xx + u(1 − u)(u − a) (dx 0.1, 150 time units) gives 0.3532, within 0.1%. |
| Symmetric branch ratio | **Cited** 3/2 condition: Ermentrout's equivalent-cylinder notes (Rall), worked example d^(3/2) sums 1+1+1 = 3 | **Computed** 2^(−2/3) = 0.62996, so 0.6300 checks. |
| Front shape | derived from the row | **Computed** v(0) = 0.5; v(√2) = 0.26894; 10% to 90% width = 2 ln 9 √(2D) = 6.2147 for D = 1. |
| Front speed against a | row | **Computed** c = 0.70711, 0.56569, 0.35355, 0.14142, 0, −0.35355, −0.70711 for a = 0, 0.1, 0.25, 0.4, 0.5, 0.75, 1. The front stalls at a = 0.5 and **retreats** for a > 0.5. |

**A correction to the brief (not to the maths row).** The brief tapers the fibres "10 -> 2 px" over five levels (1, 2, 4, 8, 16). Rall's law with a 10 px trunk gives 10, 6.300, 3.969, 2.500, **1.575 px** (**Computed**). For 2 px terminals the trunk must be **12.70 px**; a plain geometric 10 to 2 taper needs a ratio of 0.6687 per level, which breaks the 3/2 law (Σd^(3/2) ÷ d_p^(3/2) = 1.094 instead of 1). The maths row stands; the brief's taper needs fixing (the lead reports it). Our reading: prefer 12.70 to 2.00 px, which keeps the brief's 2 px terminal hairline; a 12 px trunk ending at 1.89 px also obeys the law.

**Equal time per level (Computed, Our reading on the use).** If each level has the same electrotonic length (the equivalent-cylinder condition), physical length goes as λ ∝ √d, giving length ratios 1, 0.7937, 0.6300, 0.5000, 0.3969 (sum 3.3205). Over the brief's 1300 px path that is 391.5, 310.7, 246.6, 195.8 and 155.4 px (cumulative 391.5, 702.2, 948.8, 1144.6, 1300). Front speed also goes as √d, so the front spends the same time in every level: rpm fraction maps linearly to electrotonic distance X and to the level count, which is what a tach needs. An active front crosses a Rall-matched branch point (geometric ratio 1) with its shape and dimensionless velocity unchanged (**Cited**, Goldstein and Rall 1974, Biophys J 14:731, abstract, PMC1334570; checked 2026-12-01), so the front needs no pause at a node.

**Spike highlight along the tree (Computed from B4).** Mapping the 1300 px path to 400 µm of trunk, the default (no dSpike) highlight amplitude e^(−x/255 µm) is 0.624, 0.429, 0.318, 0.251 and 0.208 at the ends of the five levels. A dSpike adds a distal second zone (Park Fig. 2h): MODEL.

**Why a front and not a pulse (Our reading).** The Nagumo bistable front has no recovery: once lit, a fibre stays lit, which is a bar-graph tach. A real action potential is a pulse with recovery and refractoriness, which is FitzHugh–Nagumo: v' = v − v³/3 − w + RI, τw' = v + a − bw (**Cited**, Wikipedia FHN, with a = 0.7, b = 0.8, τ = 12.5 in its figures). Use the front for the fill and an FHN-style recovery variable only for the 2-node spike and the after-hyperpolarisation trail.

**Reference neuron numbers** (for the board and labels, not for tests):
- Hodgkin–Huxley 1952 squid axon, space-clamped, 6.3 °C (**Computed**, standard HH rate equations from Wikipedia, gNa 120, gK 36, gL 0.3 mS/cm²): peak +41.0 mV, minimum −76.2 mV, half-width 1.47 ms. Paired-pulse test: no second spike at 3 to 5 ms even at 25 times threshold (absolute refractory between 2 and 3 ms), and a normal stimulus fires again only after 10 to 12 ms (relative refractory).
- HH cable, radius 238 µm, Ri 35.4 Ω cm, φ = 3^((T − 6.3)/10): **Computed** 12.32 m/s at 6.3 °C and **18.74 m/s at 18.5 °C**. Hodgkin and Huxley's computed 18.8 m/s at 18.5 °C is **Cited** (their propagated-AP figure as reproduced in secondary sources, checked 2026-12-01); the measured 21.2 m/s stays **unconfirmed** (the 1952 PDF is a scan without a text layer; the dash does not need it).
- Mammalian textbook values (**Cited**, Guelph): rest −70 mV, threshold −55 mV, peak about +30 mV, the whole action potential within about 2 ms, all or nothing; StatPearls gives −60 mV to +40 mV.
- Izhikevich 2003 (**Cited**, Musacchio's summary of the paper): v' = 0.04v² + 5v + 140 − u + I, u' = a(bv − u), reset at 30 mV to c with u += d; regular spiking a, b, c, d = 0.02, 0.2, −65, 8. A cheap alternative for the soma's "firing" if the board wants one.
- Engine against neuron (**Computed**, Our reading): a four-stroke fires rpm ÷ 60 × cylinders ÷ 2 times a second: 26.7 Hz at 800 rpm on four cylinders, 400 Hz at 6,000 rpm on a V8, 1,500 Hz at 18,000 rpm on a V10. Real neurons top out near 1 ÷ refractory period, a few hundred Hz: an honest metaphor for the limiter.

**Unit tests to assert:** c(D = 1, a = 0.25) = 0.35355; c(a = 0.5) = 0; c(a = 0.75) = −0.35355; Rall ratio 0.62996; diameters from 12.70 px end at 2.000 px (or from 10 px at 1.575 px); length ratios √(d/d₀) with sum 3.3205; v(√2) = 0.26894; e^(−400/255) = 0.208.

## 5. Telemetry mapping

| Visual part | Input (`Signals` / packet) | Status | Transform |
|---|---|---|---|
| Front position in the tree | `rpm`, `idle_rpm`, `shift_rpm` | verified | X = X_tot × clamp((rpm − idle) ÷ (0.75 shift − idle)), `ribbon` spring; Nagumo sigmoid edge |
| Bouton shift strip (16, outside-in) | `rpm`, `shift_rpm`, per-gear thresholds | verified | 75% to 100% of shift rpm, 0 ms attack, ≤ 50 ms release, hysteresis 100 rpm |
| Limiter strobe | `rpm` ≥ limiter threshold | verified | 10 Hz, 50% duty, boutons only; reduced flash: 2 Hz breath |
| Soma glyph | `gear` | verified | R, N, 1 to 10+; TOKENS gear change |
| Speed | `speed`, `unit` | verified | Saira 200, cap 100, change only when |v − shown| ≥ 0.6 |
| Spike height at the front | `throttle` | verified | brief: amplitude × throttle; decays e^(−x/λ) by level (MODEL) |
| Distal plateau (dSpike) | `throttle` held ≥ 150 ms, `rpm_rate` > 0, `brake` < 5% | verified | a second amplification zone on levels 4 and 5 (MODEL) |
| Retreat speed after upshift | `gear` rising edge, `rpm` | verified | Nagumo c with a > 0.5, capped; AHP trail 150 ms |
| Input traces (rank 4) | `throttle`, `brake`, `steer` | verified | three 512-point polylines, scroll on `timestamp`, flat under constant input |
| Soma rim gap | `clutch` | decoded, offset confirmed at check C | gap angle = clutch × 90°; fallback: none (hide the gap) |
| Light azimuth, tree lean | `g_lat` (felt, −acceleration_x) | verified | `light` spring; lean ≤ 2 px |
| Membrane rim thickness at limiter | limiter state | verified | 1 to 3 px, accent, steady |
| Vesicle burst | `gear` rising edge | verified | 12 particles, 150 ms, 250 ms lockout |
| Optional micro labels | `power`, `torque` | power verified; torque decoded, offset confirmed at check C | torque fallback = power × 60 ÷ (2π rpm) |

### What the game cannot send

The benchmark is a lab rig, so the parts to replace are its signals, not car functions. Each gets a bold replacement driven by telemetry; one per part is **recommended**.

1. **Real membrane voltage.** **Recommended: the Nagumo front driven by rpm**, labelled MODEL on the dash. Second: an FHN pulse train at the soma whose rate is the engine firing rate rpm ÷ 60 × cylinders ÷ 2 (`cylinders` decoded, offset confirmed at check C; fallback 4), shown as a slow-down visual alias, never as a real frequency.
2. **Where synaptic input lands on the tree.** **Recommended: steer as lateralised distal input**: steering left raises the left half-crown's resting luminance by up to 6%, right the right (signed, sprung, idle still). Second: the four subtrees of level 2 take `tyre_combined_slip` FL, FR, RL, RR (decoded, offset confirmed at check C), so a sliding wheel "depolarises" its quarter of the tree.
3. **The optogenetic stimulus patch (blue light on a dendrite).** **Recommended: boost as the stimulus**: a soft patch at the trunk base whose radius grows with `boost` (verified). Second: `handbrake` (decoded, check C) as a brief stimulus mark at the crown.
4. **The grey 2P structural image.** **Recommended: the dark tree at alpha 22 (brief) over a ComfyUI neuropil defocus plate** (LIBRARY GAP below), parallaxed 0 / 2 px per g. Second: Rall-correct spines along the fibres from a computed strip.
5. **EEG brain waves** (the brief's word; an EEG records the scalp, not one neuron). **Recommended: keep the three input traces and call them patch traces**, like the soma recording under Park Fig. 1b. Second: **a kymograph of the front** (Park Fig. 2g): rpm history as a slanted band per pull, soma at the bottom, so each upshift is a visible diagonal.
6. **The microscope's scale bar and time stamp.** **Recommended: a scale bar of distance per second** (speed in m per 1 s, from `speed`), labelled in Chakra Petch micro type. Second: `current_lap` time as the time stamp (decoded, check C; fallback: a session timer from `timestamp`).
7. **Preparation temperature** (HH speeds scale with Q10 = 3). Second-tier idea: mean `tyre_temp` (decoded, check C) narrows the spike highlight as the tyres warm, φ = 3^((T − T_ref)/10), MODEL. No fallback; hide when unavailable.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max.** Span = max(0.75 shift − idle, 500 rpm); with max rpm under 1,000 the front and boutons stay dark and gear and speed still draw.
- **12,000+ rpm and 4,500 rpm diesels.** Fraction-based, so the tree is the same; only the per-gear thresholds change. The engine-rate idea (section 5, item 1) caps its visual alias at the frame rate.
- **EVs.** Idle 0, single gear: the front starts at the root; the gear glyph follows kit rules; no shift strobe if the car never reaches a limiter.
- **Reverse, neutral, gear above 10.** R and N in the soma; two digits fit the 260 px soma only if cap 210 Saira Condensed 800 is fitted to the circle (check on the board; scale to fit).
- **mph and km/h, hp and kW.** From `unit` and `power_unit`; the scale bar idea uses metres either way.
- **Limiter bounce (about 50 rpm a frame).** The front is sprung; boutons use 100 rpm hysteresis; the strobe latches for 150 ms; the plateau holds 300 ms after the last limiter frame.
- **Spikes and crashes (huge G), airborne.** Lean and light clamp; the vesicle burst is gear-only, never G; airborne free-revving simply moves the front.
- **Stale or paused stream.** The host hides the dash.
- **Palette extremes and random palettes.** The front is primary lifted to white; if primary is already near white, the front keeps width (2-node spike) and the plateau uses accent. A red primary hands structure over to accent so red stays reserved (as in `F35HelmetHmd`).
- **Font swap.** The soma glyph is fitted to the 260 px circle whatever the display font.
- **Cockpit only.** No hood variant is listed.
- **Reduced flash.** Strobe becomes a 2 Hz breath; the vesicle burst becomes a 150 ms rim brightening; the AHP trail stays (it is a dimming).
- **Colour-only cues and colour vision.** Shift stages are also a count (outside-in); brake is trace 2 by position; the dSpike plateau also widens the fibres by 1 px; the front is a position.

## 7. Signature moments

**Limiter / shift strobe** (only the bouton strip strobes):
- A. The brief: boutons strobe at 10 Hz, soma membrane thickens to 3 px in accent, steady.
- B. **Recommended: BAC plateau.** As the boutons fill, the crown (levels 4 and 5) settles into a steady plateau glow in accent at ≤ 70% luminance (Larkum's calcium plateau), held while throttle stays on, while only the bouton strip strobes. Braking erases it instantly (inhibition blocks the calcium spike). Keep A's steady 3 px membrane.
- C. Refractory hold: the front stops one node short of the crown and the last node shows a dim "refractory" band, a still sign that the cell is saturated.

**Gear change:**
- A. The brief: 12 vesicles burst from the soma rim for 150 ms.
- B. **Recommended: front retreat with after-hyperpolarisation.** On a rising gear edge the front runs back to the new rpm at the Nagumo retreat speed (a > 0.5, capped at the `snap` spring), and the fibres it leaves dip below rest (alpha 22 to 12) for 150 ms before recovering, like the undershoot after a real spike. Keep A's burst as the event, with a 250 ms refractory lockout. The soma glyph change follows TOKENS.
- C. The kymograph (section 5, item 5) gains a diagonal band per shift, a record of each pull.

## 8. What it needs from the 4K library

From the pre-build kit (PR #18 branch, `kits.rs` and `assets/clusters/neural_cyber_synapse/prebuild/manifest.json`):
- `soma_membrane_grain` (computed, seamless 4096² master, seed 370001): faint fibres and 34 px granules, grey 0.38 to 0.6, with height and normal: optional modulation inside the 260 px soma; a gradient is the fallback. No sprites, swatches or ComfyUI textures were pre-built.

Shared parts it can reuse: `shift_led_32_off` / `_on` (SimInputTrace, SimPitWall) as a stand-in for the bouton caps if the board accepts 32 px; existing family plates in `assets/scifi/` (dot grids at 2k only, `plate_energy_core.png`) as references, not as runtime 4K assets; Saira, Saira Condensed and Chakra Petch fonts in `assets/fonts/`.

The asset rules ask for at least one bespoke ComfyUI and one bespoke Blender asset, both visibly used. Still needed:

LIBRARY GAP: `synaptic_bouton_30` off and on, Blender sprite, 30 px at 1:1 (2x master), rest plus the two G-swing keys: a glassy translucent bulb on a short neck, tinted by the kit; the 16 boutons are the shift strip and must read as rendered objects. Blender hero library.

LIBRARY GAP: `soma_body_260`, Blender sprite, 260 px (the brief's size): a thin translucent membrane shell with subsurface scatter and a lit 1 px rim, dark interior so the gear keeps 7:1; rest plus two G-swing keys. Blender hero library.

LIBRARY GAP: `neuropil_defocus_4096`, ComfyUI (SDXL base and refiner), seamless 4096² greyscale: out-of-focus fluorescent neuropil (blurred processes and puncta, like a confocal stack's haze), luminance ≤ 6% after tint, tinted by the palette: the depth behind the tree. Dressing only, never the figure.

LIBRARY GAP: `dendrite_spine_strip`, computed (CPU, seeded), 4096 × 128 seamless alpha strip of stubby and mushroom spines 1 to 3 px long, to edge the fibres at 1:1. asset-forge `prebuild` computed map.

LIBRARY GAP: `vesicle_16`, Blender sprite, 16 px: a clear membrane sphere with a specular dot, for the 12-particle upshift burst.

## 9. Departures and open questions for the board

1. **Neuron type.** The planar symmetric fan looks Purkinje, but Purkinje dendrites barely carry fast somatic spikes (B5 note); the physics is pyramidal. Recommended: stylised apical tree, pyramidal behaviour, Purkinje image for look only.
2. **Fibre taper.** 10 to 2 px breaks Rall's law; use 12.70 to 2.00 px or 10 to 1.575 px (section 4).
3. **Level lengths.** Recommend the √d lengths (391.5 to 155.4 px) so the front spends equal time per level; the board may scale the total.
4. **"EEG" renamed** to patch traces, or replaced by the kymograph (section 5, item 5).
5. **Saltatory conduction** (brief's references) belongs to myelinated axons, not dendrites: drop node beads from the tree; an axon below the soma is possible but would crowd ranks 1 and 2.
6. **Benchmark colours.** Park's maps use a heat-map LUT and Brainbow uses many hues; this Sci-Fi dash keeps palette roles: amplitude is luminance of primary, the plateau is accent, red reserved.
7. **Spike height.** The brief scales it with throttle; research adds decrement with distance and the dSpike second zone. Recommended: both, labelled MODEL.
8. **Customisable without losing the look** (TJS, 10:55, "you can change for example needle color etc"):

| Part | Maps to | Default |
|---|---|---|
| Fibre and front colour | palette `primary` (front lifted to white) | factory primary |
| Plateau and limiter membrane | palette `accent` | factory accent |
| Bouton stages | `go` / `warning` / `shift` roles | factory |
| Membrane rim and traces | `secondary`, `warning` for brake | factory |
| Gear and speed font | display and text font roles | Saira Condensed 800, Saira 200 |
| Dark-fibre alpha | `config.extra` | 22 |
| Neuropil plate brightness and on/off | `config.extra` | 6%, on |
| Spine detail on/off | `config.extra` | on |
| Rank-4 panel: patch traces or kymograph | `config.extra` | patch traces |

## 10. Sources

Benchmark and dendritic physiology
- Park, Wong-Campos et al., Dendritic excitations govern back-propagation via a spike-rate accelerometer (preprint v3, PMC): https://pmc.ncbi.nlm.nih.gov/articles/PMC10312650/
- Authors' summary: https://brain.harvard.edu/hbi_news/excitement-over-dendritic-excitations/
- Stuart and Sakmann 1994, Nature 367: https://www.nature.com/articles/367069a0
- Stuart, Schiller and Sakmann 1997, J Physiol 505: https://pmc.ncbi.nlm.nih.gov/articles/PMC1160040/
- Larkum, Zhu and Sakmann 1999, Nature 398: https://www.nature.com/articles/18686

Neuron models and the action potential
- Hodgkin–Huxley model (equations and rate functions): https://en.wikipedia.org/wiki/Hodgkin%E2%80%93Huxley_model
- Hodgkin and Huxley 1952 (to check at step 1): https://pmc.ncbi.nlm.nih.gov/articles/PMC1392413
- Squid giant axon: https://en.wikipedia.org/wiki/Squid_giant_axon
- FitzHugh–Nagumo model: https://en.wikipedia.org/wiki/FitzHugh%E2%80%93Nagumo_model
- Coombes, lecture notes, bistable front §3: https://www.maths.nottingham.ac.uk/plp/pmzsc/pdfs/coombes-1.pdf
- Izhikevich 2003: https://www.izhikevich.org/publications/spikes.htm and parameter summary https://www.fabriziomusacchio.com/blog/2024-04-29-izhikevich_model/
- Action potentials, Human Physiology (Guelph): https://books.lib.uoguelph.ca/human-physiology/chapter/action-potentials/
- StatPearls, Neuron Action Potential: https://www.ncbi.nlm.nih.gov/books/NBK546639/

Dendritic geometry
- Ermentrout, Equivalent cylinders (Rall's 3/2 rule): https://sites.pitt.edu/~phase/bard/bardware/classes/passive2/node14.html

Images
- https://commons.wikimedia.org/wiki/File:All_that_glitters_in_the_brain.jpg
- https://commons.wikimedia.org/wiki/File:PurkinjeCell.jpg
- https://commons.wikimedia.org/wiki/File:Purkinje_cell_dendritic_spike.png
- https://commons.wikimedia.org/wiki/File:L5_pyramidal_neuron_and_BAC_firing.png
- https://commons.wikimedia.org/wiki/File:Purkinje_cell_model.gif
- https://commons.wikimedia.org/wiki/Category:Purkinje_cells
- https://en.wikipedia.org/wiki/Brainbow

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Sci-Fi maths row), `CLUSTER_PROMPT.md`, `docs/design/families/sci-fi.md`, `docs/design/TOKENS.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, PR #18 branch `PREBUILD.md`, `kits.rs` and `assets/clusters/neural_cyber_synapse/prebuild/manifest.json`.

## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

Step 1 (R&D) was finished ahead of the dash thread by the orch-sci-fi conductor's research pass. Nothing was committed by that pass; the build thread commits this file with its first commit.

### 11.1 Done, and what the build thread can now skip

| Item | State | The build thread |
|---|---|---|
| Fact check of sections 1 and 4 against sources (11.2) | done | skips; reads 11.2 |
| Reference photos: Drive rows 3 to 7 copied, Park Fig. 1 to 3 and five more fetched to `D:\FH6\dashes\neural_cyber_synapse\references\` (15 images, `SOURCES.md` with URL, licence, content and hash) | done | skips; copies the new files to the Drive folder if wanted |
| 5-golden benchmark inspection (11.3) | done | skips |
| Kit and prebuild reuse gate, pre-Penpot lines `KPR1` to `KPR5` (11.4) | done | skips; still owes `KPR8` before using any prebuilt texture |
| Unit-test values (section 4, "Unit tests to assert") | checked analytically (11.2) | writes the tests |
| Board geometry (11.5) | done | starts the Penpot board from these coordinates instead of from a blank page |
| `LIBRARY GAP:` lines (section 8) | unchanged | still sends them to the pre-build thread; 11.4 shows existing hero parts cover the three Blender sprites |
| Penpot board, direction check, assets, code | not started | does them |

### 11.2 Fact check (2026-12-01)

| Fact | Label | Source or working |
|---|---|---|
| Benchmark paper: Park, Wong-Campos, Itkis, Lee, … Lavis, Cohen, Nat Commun 16, 1333 (4 Feb 2025), doi 10.1038/s41467-025-55819-9 | Cited | Crossref record; IDEAS/RePEc listing; PMC10312650 is the bioRxiv v3 (18 May 2024) |
| Licence of the paper and its figures is **CC BY-NC-ND 4.0**, not CC BY | Cited | Crossref licence field; PMC page. The figures are reference only: no traced or adapted asset |
| Fig. 1d amplitude map, 1e delay map (0 to 2.5 ms), 1f sub-frame wavefront frames from −0.10 to 3.08 ms; SNAPT gives 25 µs resolution | Cited | published Fig. 1 (saved) and PMC Results |
| Fig. 2g kymographs, "soma is at the top and the distal apical dendrites are at the bottom" | Cited | PMC caption; published Fig. 2 (saved) |
| bAP decay length constant 255 ± 10 µm, mean ± s.e.m., n = 93 spikes (for bAPs without a dSpike) | Cited | PMC text. Precision added: the 255 µm applies to −dSpike events |
| dSpikes "if and only if" the distal dendrites were depolarised ≥ 15 ms before the bAP | Cited | PMC text |
| In Fig. 1 the CA1 tree lies horizontal with the soma on the right; in Fig. 2d to 2f it is vertical, soma at top. Our tree is upright, soma at the bottom | Our reading | the dash grows the tree up from the gear; the kymograph idea (section 5, item 5) keeps soma at the bottom so a pull rises |
| Nagumo front: Coombes §3 (pp. 8 to 9) writes v_t = v_xx + f(v), f(v) = v(v − 1)(α − v), front v = 1/(1 + exp[−(x + ct)/√2]), c = ±(2α − 1)/√2 | Cited | Coombes notes, text extracted from the PDF |
| The catalog form v = 1/(1 + exp((x − ct)/√(2D))), c = √(D/2)(1 − 2a) | Computed | substitute u = 1/(1 + e^(z/√2)), z = x − ct, D = 1: u′ = −u(1 − u)/√2, u″ = u(1 − u)(1 − 2u)/2; −cu′ = u″ + u(1 − u)(u − a) gives c/√2 = 1/2 − a. Rescaling x by √D gives √(D/2)(1 − 2a). It is Coombes' front mirrored (x → −x). c(D = 1, a = 0.25) = 0.35355 |
| Rall's 3/2 law d₀^(3/2) = d₁^(3/2) + d₂^(3/2); λ = √((d/4)·R_M/R_A) | Cited | Ermentrout, equivalent cylinders. His example λ 289 µm (d = 1) and 416 µm (d = 2.08) obeys √d: 289 × √2.08 = 417 |
| Rall widths 12.700, 8.000, 5.040, 3.175, 2.000 px (ratio 2^(−2/3) = 0.62996); from 10 px: 10, 6.300, 3.969, 2.500, 1.575 | Computed | 12.7 × 0.62996ⁿ |
| A matched (GR = 1) branch point leaves AP shape and dimensionless velocity unchanged | Cited | Goldstein and Rall 1974, abstract (PMC1334570) |
| bAP peak about 0.5 m/s; half-width grows and rate of rise falls with distance; decrement is frequency dependent | Cited | Stuart, Schiller and Sakmann 1997, abstract point 3 |
| Stuart and Sakmann 1994 and Larkum et al. 1999 quotes | Cited 2026-11-28 | not re-read today |
| Purkinje dendrites radiate as a flat fan; pyramidal cells have basal dendrites plus one apical dendrite ending in a tuft | Cited | Fiala and Harris 1999 taxonomy, UT Austin SynapseWeb, "Dendritic arborization patterns" |
| A strictly symmetric planar binary fan is neither cell: it is a stylised tree with pyramidal physics | Our reading | as section 9, item 1 |
| Cajal 1899, Purkinje (A) and granule (B) cells of the pigeon cerebellum, public domain | Cited | Commons file page |
| HH computed 18.8 m/s at 18.5 °C | Cited | secondary reproductions of the 1952 figure |
| HH measured 21.2 m/s | Unconfirmed | 1952 PDF is a scan with no text layer; not needed by the dash |

### 11.3 Five-golden inspection (`tests/golden/images/`, read 2026-12-01)

| Golden | This dash takes | This dash avoids |
|---|---|---|
| `LiquidGlass` (02, cockpit) | Detached pieces on true black with wide black gaps; one round hero body around the gear with a single lit rim (the soma); a thin rail whose bright head marks the live value (the spike at the front) | Glass lenses, pill capsules behind speed and data, grey shift pods visible at rest, any refraction in the soma (it is a membrane, not a lens) |
| `PorscheAnalog` (02) | Rendered hardware depth for the few physical parts (boutons, soma shell from Blender); tabular speed hierarchy | Dials, ticks and numerals around the tree, metal bezels, needle hubs |
| `BoschDdu` (03, redline) | Strict rank order; LED caps that read as objects (the boutons); sparse micro labels | The housing, tile grid, section headers, blue fills behind values |
| `Gt7HoodPro` (hood 02) | Dark-until-alert strip; hairline elements and black keylines only | The boxed plinth bar; hood view is out of scope (cockpit only) |
| `RetroCyber` (02, family pattern-setter) | Outside-in strip; accent reserved for shift and limiter; unglowing rank 4; still at idle | Chamfer bezel, VFD cavity, scanlines, 7-segment and ghost-888 digits, the chevron staircase |

### 11.4 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. `assets/clusters/neural_cyber_synapse/prebuild/manifest.json` lists one item, `soma_membrane_grain` (computed, 4096² master, seed 370001, no runtime copy, no sprites). Drive `prebuild/computed/` holds its colour, height and normal masters, `prebuild/textures/soma_membrane_grain.png` a copy. `D:\FH6\dashes\neural_cyber_synapse\` has empty `boards\` and `masters\`, four scaffold renders in `renders\goldens-main\`, and a `research\` copy of this file.
- `KPR2`: yes. Fibres: `Shape::Polyline` (constant width per level, which is what Rall gives), flattened once at load; the lit front draws a prefix slice of the same point array (no allocation). Bouton necks: `Shape::Line` (tapered). Soma rim and clutch gap: `Shape::Circle`, `Shape::Arc`. Vesicles: `particles::Emitter` (capacity 12). Springs, hysteresis, strobe: `anim::Spring`, `Hysteresis`, `Strobe`, `StrobeClock`. Gear legibility: `pool.rs` `Pool`. Bloom on front, boutons and gear only. Text: MTSDF Saira, Saira Condensed, Chakra Petch. Optical glass, fluid, mesh and scrim: not used.
- `KPR3`: yes. `common::HeroGear`, `common::TabularSpeed`, `common::ShiftLights` with `draw_at` (custom centres) and `shift::PodStyle`, `shift::LimiterCue`, `common::VirtualLight` (G light), `label::micro_label` and `label::logo_zone`, `glass_plate::dimming_pad` for the gear pad. `housing.rs`: no housing (detached concept). `review.rs`: `ReviewState`, `STATES`, `Driver`; `RACE_PAGE` and `LapTracker` are not on this head.
- `KPR4`: yes. No cloud job queued; `tools/asset-forge/src/recipes/neural_cyber_synapse.rs` is the empty stub. The three Blender gaps map to existing hero parts: bouton = `Part::lathe` (bulb on a neck) with `mat::glass` or enamel-style SSS; soma shell = `Part::dome` or `Part::crystal` with `mat::glass`; vesicle = `Part::jewel` or `Part::dome` at 16 px. The neuropil plate goes through `hero::sdxl`.
- `KPR5`: yes. One departure: the kit has no Bézier primitive, so the 31 fibres are cubic Béziers flattened to polylines at load (fixed arrays). No new optical effect.
- `KPR6`, `KPR7`: NOT ASSESSED (closing review).
- `KPR8`: no. Neither the computed `soma_membrane_grain` master nor the Drive file `comfyui/hero_soma_membrane_grain_seam_00001_.png` has been inspected at 1:1.
- `KPR9`: NOT ASSESSED (no SDXL prompt written for this dash yet).
- Findings:
  - Drive `neural_cyber_synapse/comfyui/hero_soma_membrane_grain_seam_00001_.png` (18.8 MB) is not in the manifest; its prompt and seed are unknown. The build thread asks the pre-build thread for its recipe before using it, or ignores it.

### 11.5 Board geometry (cockpit)

Local 4K px around the anchor; up is negative y. 4K screen = (1920 + x, 1835 + y). Envelope (kit `Layout`, `data/design_tokens.json`): x −720 to 720, y −320 to 240; on screen (1200, 1515) to (2640, 2075).

**Vertical budget (Computed).** Soma 260 px plus a 30 px crown strip plus rank 4 leave about 200 px of height for five levels. So the brief's "1300 px" is read as the crown's span, not the fibre path: a 1300 px soma-to-tip path cannot fit. Each fibre path from soma top to bouton is about 710 px (sum of chords).

| Element | Local | 4K screen | Notes |
|---|---|---|---|
| Bouton strip | 16 boutons Ø30, centres y −292, x_j = (j − 7.5) × 84.667 for j = 0 to 15: ±42.3, ±127.0, ±211.7, ±296.3, ±381.0, ±465.7, ±550.3, ±635.0 | y 1543; x 1285.0, 1369.7, 1454.3, 1539.0, 1623.7, 1708.3, 1793.0, 1877.7, 1962.3, 2047.0, 2131.7, 2216.3, 2301.0, 2385.7, 2470.3, 2555.0 | Span 1300 (−650 to 650); 13 px under the envelope top; fills outside-in (j = 0 and 15 first). 30 ≤ 42 strip max, 1300 ≥ 720 row min |
| L5 terminals (bouton necks) | (x_j, −277) | y 1558 | 16 fibres, width 2.000 |
| B4 nodes | x ±84.7, ±254.0, ±423.3, ±592.7; y −245 | x 1835.3, 2004.7, 1666.0, 2174.0, 1496.7, 2343.3, 1327.3, 2512.7; y 1590 | 8 fibres up to here, width 3.175 |
| B3 nodes | x ±169.3, ±508.0; y −210 | x 1750.7, 2089.3, 1412.0, 2428.0; y 1625 | 4 fibres, width 5.040 |
| B2 nodes | x ±338.7; y −170 | x 1581.3, 2258.7; y 1665 | 2 fibres, width 8.000 |
| B1 (trunk top) | (0, −125) | (1920, 1710) | trunk from soma top (0, −75), width 12.700 |
| Soma | centre (0, 55), r 130 | (1920, 1890); spans y 1760 to 2020 | 1 px rim (3 px accent at the limiter); gear Saira Condensed 800 cap 210 centred |
| Speed | Saira 200 cap 100, left edge x 175, cap top y 5, baseline y 105; unit label under at y 125 | x from 2095; y 1840 to 1940 | about 290 px from the gear centre (≤ 460); 130 px under the lowest right fibre |
| Logo zone (mirror of speed) | centred (−300, 55); crest ≤ 96, wordmark ≤ 220 × 44, or the custom name | (1620, 1890) | fills the void left of the soma; required by the OSD and logo rule |
| Patch-trace raster (rank 4) | x −150 to 640, y 196 to 236; three 1 px traces on baselines y 202, 216, 230 | x 1770 to 2560; y 2031 to 2071 | under soma and speed; unglowing; 512 points over 790 px |

Node x is the mean of its terminals, so the tree is exactly symmetric. Each fibre is a cubic Bézier P0 → P3 with c1 = P0 + (0, −0.55 Δy) and c2 = P3 + (0, +0.55 Δy): vertical tangents at both ends, so daughters leave a node together and part (Our reading; the board may soften level 2, which is nearly flat at Δx 338.7 over Δy 45). Front mapping: tach fraction f (idle to 0.75 shift) gives X = 5f; the front is in level ⌊X⌋ + 1 at arc fraction X − ⌊X⌋ on every branch of that level, so each level takes the same share of the rpm (equal electrotonic length per level, section 4). Tree lean ≤ 2 px stays inside the margins.

**Sibling separation (Our reading).** The risk is the shared silhouette "round gear body low, structure rising to a straight crown strip": `EvaBioSync` (hex wings sweeping up to a 36 px 14-pod strip) and `ArcLadderCascade` (220° horseshoe of radius 260 around the gear, straight 36 px 15-pod crown strip) are closest; `ChronoEventHorizon` (1100 × 190 inclined disc, curved 15-pod strip on the lensed arc) and `SolarisWarpCore` (twin 90 × 380 columns, 12-pod strip on their caps) are further. Keep apart by: open hairline branching only (no closed cells, no ring or arc around the soma, no columns); the strip is the tree's own endpoints (each bouton sits on its fibre, no gap or rail), 16 pods at 30 px, the thinnest and widest-spaced strip of the five; the tach lights root-outward from the centre, unlike EvaBio's tips-inward cells. The direction check's thumbnail sheet against all four is the test.

### 11.6 Open questions

1. Rank 4 gets only 40 px under the soma (three traces 14 px apart). Option B: soma centre y 105 (tree gets 252 px of height), raster under the speed only. B breaks "rank 4 under speed and gear" for the soma half.
2. Level 2 is almost horizontal (a candelabra arm). Accept, or curve it down through the speed's free band?
3. Is the logo zone left of the soma (mirroring the speed) acceptable, or should power and torque micro labels take that side and the logo go elsewhere?
4. Boutons at 84.7 px pitch leave 54.7 px gaps: a dotted row, not a bar. Acceptable for the shift read, or bigger boutons (up to 42 px)?
5. Provenance of the unlisted Drive file `comfyui/hero_soma_membrane_grain_seam_00001_.png` (11.4).
6. Park figures are CC BY-NC-ND: reference only. Confirm no derived plate is wanted from them.

### 11.7 Sources added 2026-12-01

- Published benchmark: https://www.nature.com/articles/s41467-025-55819-9 (Crossref: https://api.crossref.org/works/10.1038/s41467-025-55819-9)
- Goldstein and Rall 1974: https://pmc.ncbi.nlm.nih.gov/articles/PMC1334570
- Fiala and Harris 1999 taxonomy: https://synapseweb.clm.utexas.edu/tutorials/morphology-dendrites/dendritic-arborization-patterns
- Cajal 1899 cortex drawings: https://commons.wikimedia.org/wiki/File:Cajal_cortex_drawings.png
- Cajal auditory cortex neurons: https://commons.wikimedia.org/wiki/File:Cajal_actx_inter.jpg
- GFP pyramidal neuron (CC BY 2.5): https://commons.wikimedia.org/wiki/File:GFPneuron.png
- Golgi pyramidal hippocampal neuron (CC BY-SA 2.5): https://commons.wikimedia.org/wiki/File:Pyramidal_hippocampal_neuron_40x.jpg

### 11.6 Board round 3 (orch-reviewers' round 2 findings, 2026-12-09)
- Tree: fibre widths now differ left and right (the right side 0.72 to 0.82 ×, each fibre jittered 0.8 to 1.2 ×, seeded), and ten short twigs leave the fine fibres at irregular points, more on the left. On the board this only softens the mirror: the lit front still reads as a bracket. The real fix is geometry: the build grows a seeded, non-mirrored Rall tree (unequal daughter angles and lengths per branch point, diameters d^1.5 = d1^1.5 + d2^1.5 with unequal splits). Logged as partly; a redrawn tree needs a new layout pass.
- Static cap: MPH at white 0.48 (luminance about 0.20) and 40 px (was 28 px); the logo zone and trace labels at 0.48.
- Traces: live, full white, 2.5 px; rows 17 px apart (y 2029, 2046, 2063), clear of the soma; one label per row at 17 px.
- Idle: the depolarisation front (with the trunk-top bead) at opacity 0.25. Redline: the front and spike at 0.6, so the bouton strip and the gear lead.
- Not changed: the boutons against the lit tree in drift (the strip is rpm, the tree is the front; the build keeps them in one source of truth).

### 11.7 Board round 4 (orch-reviewers' r3 re-gate, 2026-12-09)
- MPH: still at the 0.20 static cap, now 60 px at weight 600 and set beside the speed digits (baseline-aligned, 18 px gap) instead of under them, so it clears the trace rows.
- Traces: 4 px, rows 24 px apart (y 2022, 2046, 2070), each full white. Labels at 22 px, weight 700, at the static cap.
- Exports `r4_*.png`; the tree stays logged for the build or a later round.

### 11.8 Board round 5 (orch-reviewers' r4 re-gate, 2026-12-09)
- THR/BRK/STR: the board pixels were already at the cap (`#7B7B7B`, 0.198 at 1:1); the 0.066 read at 960x540 is thin glyphs averaged with black. Fix by size, not level: 28 px at weight 700 (the heaviest the face has), right edge 35 px clear of the traces.
- Trace rows 2 to 3 px up (y 2020, 2044, 2067): nothing lit below y 2075 (measured 0 px on r5_01).
- Exports `r5_*.png`.

### 11.9 Board round 6: the non-mirrored Rall tree (build chat, 2026-12-16)
Answers the open r2 Q1 ("a living neuron rather than a bracket") on the board, before plates and code. Exports `r6_*.png` in `D:\FH6\dashes\neural_cyber_synapse\boards\`, sources and the generator in `boards\r6_src\` (drawn offline with `visual-review render-svg`; Penpot gets the reviewed final). The build ports the generator to Rust as fixed arrays computed once at load (seed 370037, xorshift64*), so the board and the dash draw the same tree.
- **Topology kept:** 1 → 2 → 4 → 8 → 16, so each level still takes an equal share of the rpm (front X = 5f) and the 16 terminals stay on the straight 30 px bouton strip at the §11.5 x positions.
- **Geometry not mirrored:** every branch point has its own height and x. Trunk top (1904, 1702), leaning 16 px left. Level 2 splits at y 1679 on the left and 1655 on the right; level 3 nodes in y 1612 to 1655 (at least 24 px above their parent), level 4 in 1584 to 1612 (at least 20 px above). Node x is its terminals' mean plus a seeded offset of up to ±40 / ±34 / ±16 px (levels 2, 3, 4).
- **Rall with unequal splits:** terminal diameters seeded 0.82 to 1.20 × 2.0 px (1.65 to 2.39 px); every parent d = (d1^1.5 + d2^1.5)^(2/3). Trunk 13.0 px, level 2 8.43 and 7.96 px. The §4 unit tests (0.62996 for a symmetric split, 12.70 px for sixteen 2.0 px tips) still hold for the law; the dash's tree is the seeded case.
- **Fibres:** cubic Béziers whose control points stay inside the chord's box (c1 = P0 + (r1 Δx, s1 Δy), c2 = P3 − (r2 Δx, s2 Δy), r ≤ 0.5, s 0.35 to 0.6), so x and y are monotone and no fibre loops or folds back (the first r6 draft with free tangents did, and read as noise). A seeded wobble of at most 2.2 px, zero at both ends; 32 points per fibre.
- **Rationed detail:** 7 blind oblique twigs on levels 1 to 3 (35 to 65° off the fibre, 14 to 42 px, d = 0.42 × host, more on the left), 37 spines of 2.5 to 4.5 px on levels 4 and 5 only (one every 30 to 55 px), a flared apical cone where the trunk leaves the soma, and two unequal basal stubs on the soma's shoulders (205° 74 px, −28° 58 px) at alpha 40 (static 0.014). Lit twigs and spines draw at 0.45 and 0.5 of the front.
- **Drift state:** the front at the terminals and the outer two bouton pairs lit, so tree and strip agree (r2 Q2).
- **Gates (visual-review glance, the r3 to r5 zones):** gear 20.8 to 20.9:1, speed 8.3 to 8.9:1, MPH 2.9 to 3.4:1, labels 2.5:1, traces 3.2 to 4.2:1, boutons lit 5.3 to 7.6:1. Static: the dark tree is under the map's threshold; the labels and logo 0.198.

### 11.10 Board round 7: the cell as one piece of lampworked glass (build chat, 2026-12-22)
Replaces r6's drawn tree and its bouton, soma and vesicle sprites with one rendered nerve cell. Reasons: the film bar of 2026-12-21, and Lead · Design's ruling on the limiter ("One piece on the gear's membrane, where the trunk enters. The sixteen endings stay as the ends of the branches, in the branch's colour, never as traffic lights."). Sources and generators: `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`.
- **Topology kept:** 1 → 2 → 4 → 8 → 16 fibres (31), seed 370037, so each level still takes an equal share of the rpm.
- **Shape, corrected against photos (11:00 UTC).** The first r7 cell read as an onion or a flask: a thin trunk on a round body. I measured the two real pyramidal cells in `references\` with their bodies scaled to one width (267 px): the trunk is 0.27 to 0.30 of the body's width in the GFP cell and 0.28 to 0.32 in the Golgi cell, one body length out, and the roots leave the corners as cones about as thick, with the underside hollow between them. Ours now: straight flanks, the corners drawn out into roots, a flat underside, and a trunk of 43 px, 0.16 of the body. That is slimmer than life on purpose: a trunk of 80 px would leave the crown no room to open.
- **Sizes:** mean diameter in the middle of each level 45, 28, 17, 11 and 5.5 px. The radii follow Rall's 3/2 rule at every fork; the last branches also thin out by a quarter towards their ends, so the bud (9 to 11 px) stands clear.
- **Fork angles:** the first seven forks open 30 to 96 degrees over the first fifth of their branches (81 to 139 before). No branch turns back towards the body, and no two cross.
- **Side branches:** 363 hair-thin ones give the crown a dendrite's outline.
- **Sources the dash's new page names, not yet opened by this chat:** dendrite dimensions, https://synapseweb.clm.utexas.edu/tutorials/morphology-dendrites/some-typical-dimensions-dendrites-few-types-neurons ; fork angles, https://link.springer.com/10.1007/s00429-016-1311-0 ; bulb and cleft, https://pmc.ncbi.nlm.nih.gov/articles/PMC6573206 ; the dip after a spike, https://pmc.ncbi.nlm.nih.gov/articles/PMC1190438 .
- **Material:** clear lampworked glass (index 1.47) with a milk-glass core inside every fibre, 0.6 of its radius. The core is what lights, and the glass round it magnifies it 1.47 times, so the light fills the fibre instead of running down it as a bright wire. Real model: the Blaschkas' glass invertebrates (`SOURCES.md`). The body is blown thin and dark inside, so the gear keeps its contrast.
- **Four pictures, one hue:** at rest the glass is unlit. In the build-up the light climbs from the trunk to the endings, which light in pairs from the outside in. At the shift point the whole tree is lit, steady and at its brightest. At the limiter the trunk goes dark, the endings hold at 60%, the body's rim lights steadily, and one white piece of 26 x 35 px where the trunk enters the body flashes at 10 Hz. The gear stays steady.
- **Colour:** the light takes the driver's primary; strength is brightness, never a second hue. The unlit glass stays grey in every colour: with a deep blue it first looked half lit, because the tint was scaled by luminance.
- **Forks:** the light's sum over the tree rises at each of 30 steps from idle to the shift point (a first version dipped by up to 4.3% at the forks).
- **Open until the graphics card has rendered it:** which glass (milky, clearer, clearest), the crown in the final light, the glance check at 960 x 540.

## Housing in the wheel delete

TJX, 2026-12-16: "see i ride in cockpit no steering wheel, i dont wanna see oem but our beatiful clustersw", and "yes each scrim and dash fit is custom for each dash we make".

**What it is.** A specimen chamber: one frameless pane of black glass fills the car's binnacle and covers the factory dials completely, and the glass nerve cell hangs in the dark behind it. The window is `#000000` wherever nothing is lit. That is the finish Lead · Design's rule gives a pane ("a HUD is a frameless pane ... a screen gets black glass"), and the placement is the scrim panel's: A, set into the binnacle as the car's own cluster, the plate at 100% and filling the opening.

**Hardware**
- **Pane:** black glass from edge to edge, no carbon, no screws, no maker's plate and no second frame. The cell is the object; anything with a texture of its own beside it would compete with it.
- **Reflection:** weak, as from real glass seen straight on. Cover glass has n = 1.5255, so one surface returns ((n - 1) / (n + 1))² = 4.3% of the light. No reflection and no shadow of the hood lip crosses the gear, the speed, the traces or the crown.
- **Edge:** a thin polished edge, dark, with one soft catch on the side that faces the key light. It keeps the static caps: 0.20 for the edge, 0.35 for the catch.
- **The cell behind it:** its light does not colour the pane. The haze ends in a soft oval before the box does, so the pane never shows as a lit rectangle.

**Fit.** One layout for every car (board r7), inside the shared compact box of 1200 x 540 with corners of 80: gear cap 184, speed cap 100. At 0.438 on the GT-R that is 81 and 44 px (floors 72 and 36); at 0.674 on the Subaru, 124 and 67 px. The limiter's piece measures 26 x 35 px at full size (limit 42) and is smaller in every car.

**Sources**
- Cover glass, design thickness 0.17 mm: ISO 8255-1:2017, https://www.iso.org/standard/72610.html ; n = 1.5255 ± 0.0015 and 0.170 ± 0.005 mm for a No. 1.5H glass: https://www.micro-shop.zeiss.com/en/us/shop/search/474030-9000-000
- Slides, n = 1.53 ± 0.02: ISO 8037-1:1986, https://cdn.standards.iteh.ai/samples/15048/fe9f69c9c2ec4aee93d647b39e076113/ISO-8037-1-1986.pdf
- Glass models of living things on black: the Blaschka invertebrates, https://mcz.harvard.edu/blaschka-glass-invertebrates (more photos in the dash's `SOURCES.md`).

**Departures.** No car carries a specimen chamber; the pane is our design. A real specimen lies flat under its cover glass, stained; ours is a solid glass model, closer to a Blaschka model in its case. The Harvard models stand on white plaster plates, not on black.

**Who builds it.** orch-scrim owns the pane and its fit to each car (`orchestrators\scrim\compact\COMPACT-BOX.md`). The dash draws no housing of its own, so `housing::default_for` has no entry for it and the OSD shows no Housing row.
