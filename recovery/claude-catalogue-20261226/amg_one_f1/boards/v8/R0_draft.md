# R0 request: AmgOneF1 board v8 and its compact layout (Build AmgOneF1 dash, {{UTC}} UTC)

A new design. TJX rejected v7 ("It's lacking a lot of depth and textures that the others have, but also creativity"). v8 keeps the real AMG ONE screen's own picture, a room in one-point perspective with the gear floating in it, and builds it as a real, ray-traced hall behind the glass. **The ceiling is the tachometer: the revs light the room.** The board is for TJX first; no dash code exists and none will before TJX's yes.

All in `D:\FH6\dashes\amg_one_f1\boards\v8\`:
- `P1_sheet.png`: the real screen, v8 at the same scale, the compact layout on the GT-R and the Subaru at 1:1
- `sheet_states.png`: seven states and two other cars (limiter at 4,500 and at 18,000); `sheet_compact.png`: the compact layout, seven states
- `sheet_shift_limiter_960.png`: shift, limiter and build-up at 960 x 540, in colour and in grey
- `sheet_fg1.png`: a film still, the real car and our crop side by side, for the metal and for the carbon; `sheet_materials_3x.png`: eight parts at 3x
- `sheet_logos.png`: the plinth with eight brands, from the widest wordmark to the narrowest emblem
- 1:1 crops `crop_<state>.png`, 2x `crop2x_<state>.png`, compact `c_crop_<state>.png`; the plates' passes and scripts: `NOTES.md`
- Penpot: page `07 · AmgOneF1`, row "v8". The room and its light are one picture per state, made from the Blender passes; every digit, line and mark on top is live text or a vector

## The three checks of Orchestrator · Hypercar
**(a) Shift against limiter (RL11, RL12, RL19).** {{A}}

**(b) Flash (RL13).** {{B}}

**(c) Cost.** {{C}}

## Numbers
{{GLANCE}}

## Please answer yes or no
1. **R0 for v8**: the hall, the ceiling as the tach, the four rev pictures.
2. **The limiter** (your general rule D). The ceiling stays lit (7 % down) and does not strobe. Both blades burn red from the corners up to the gear and stay lit. Only their two tips strobe: mirrored, white-hot, dark until the limiter, 10 Hz, lit first. They are where the limiter's own light ends, on both sides of the gear; one mark at the far right end of the ceiling would sit outside the glance. The tips read `on_limiter`; the blades and the 7 % read `limiter_held`. No digit flashes and the gear does not pulse.
3. **White numeral.** The gear's front face is brushed metal, lit white, at {{GEARL}} of relative luminance on average, over the 0.20 cap for still parts. It is live data (it changes with every gear), not a still plate. The dimmer and the pixel orbit apply to it.
4. **The housing**: a slim dark polished edge on black glass, a lip of twill carbon and an arched plinth of brushed dark titanium with the brand, as on the real tablet. Its edge is darker than the car's, because an even bright line would stand at the static cap all the way round. DESIGN_BAR section 2 says AMG dashes float by default; so it is the optional housing, and off it leaves the hall with a soft edge. My pick is on: the car's screen is a framed tablet, and the frame is where the carbon and the metal are. On or off by default?
5. **The compact layout**: the same hall without ring, boost, words and housing. Gear 196, speed 87, neighbours' digits 43, brake and power lines without words.
6. **Left out of the real screen**: selector row, battery and fuel bars, clock, icons (none is in the packet).

## Your general rules of today, answered for v8
- **A, brighter metal.** Not asked for. The frame and the ledge are my own parts, so they keep 0.20 and 0.35; the plinth and the edge copy the car's but stay under the same caps.
- **B, the ComfyUI asset.** It is the haze in the air that the beam lights up. No surface carries a generated texture. Does the haze count as this dash's ComfyUI asset, yes or no?
- **C, a row of lamps.** The ceiling has 60 light channels. (1) The press photo shows this row of rays in this place. (2) Take it away at idle and the hall has no roof. (3) Nothing else shows the revs. So it stays.
- **D, what strobes.** Answered in question 2.

## What does not pass, or is not checked yet
{{OPEN}}

## Departures from the real screen
The rays on the ceiling are the tach (on the car they are a still pattern and only the amber pointer moves). The crescents hold the gear before and the gear after (on the car R and D). BRAKE, 0, POWER stands for CHARGE, 0, POWER. The ring's nine blocks show where the load is and how large it is. Boost and this run's peak take the trip block. The floor's glow is navy, not teal: TJX, "Navy screen glow". The blades are thick and red: TJX, "Smooth thick red edges". BRAKE and POWER follow the slope of the ledge, as CHARGE and POWER do on the car. The car's shift lights on the wheel are not drawn (your ruling of 2026-12-22 07:40: "In the new design the screen alone carries the revs").

## Motion plan (IM1), one value per part per frame

| Part | Driven by | Model |
|---|---|---|
| Lit channels, head, beam | raw rpm / `limiter_rpm` | none: light has no inertia |
| Light in the room | the same rpm | the two nearest baked steps, mixed |
| Shift: whole ceiling, next gear's crescent and digit | `shift_rpm` | on the crossing frame, then steady; off 120 rpm under |
| Limiter: red blades, ceiling 7 % down | `limiter_held` | on the same frame, held 0.5 s by the kit, ended by an upshift |
| The two blade tips | `on_limiter` | 10 Hz, lit first; reduced flash: 2 Hz breath at 40 %; steady when flashing is off |
| Numeral | gear | whole on its first frame, no flourish but the light falling back |
| Boost rods, power | value | `Smoothed` 0.10 s; brake and G raw |
| Depth | `g_lat` | ceiling 2 px, housing 4 px per g, critically damped at 12 rad/s |
| Haze | speed, `g_lat` | drifts; stands still when the telemetry holds |

Next after your yes: TJX sees the board in this chat. After TJX's yes the plates go to Asset check and stage 4, then code.
