# Charm pendant (shared feature)

TJX, 2026-12-09: "each dash can have a charm pendant in 3d or 2d if its fitting can be enabled via osd".

The spec is Lead · Design's, on the FH6 drive, and it is law:

- `D:\FH6\orchestrators\reviewers\charm\CHARM-SPEC.md`: the rules CH1 to CH10, the lanes, the swing, the six charms
- `D:\FH6\orchestrators\reviewers\charm\FIT-LIST.md`: the 74 dashes, 29 "yes" and 45 "no", with each yes's render style and charms
- `D:\FH6\orchestrators\reviewers\charm\BOARD.md` and `board_v1.png`: the board and its R0 pass

This page records what the code does and where it lives. It does not replace the spec.

## Where it lives

All of it is in `crates/fh6-clusters/src/common/charm.rs`.

- **Fit list:** `FIT_LIST`, keyed by the catalog display name. It covers the whole catalog.
- **Lanes and declarations:** `CharmLane` holds the four corner lanes (cockpit left and right, hood left and right) and `CentreNotch`, the notch between two pods, whose hook, box, cord and charm size the dash brings itself (Twin Dial Charm first). `narrow` keeps a notch's charm to ±18° where the full swing would touch a glance zone. `declaration(theme)` returns each dash's `charm_lane` for the cockpit and the hood, together with its glance zones. Every dash declares no lane today. A dash adds its lane only once its next board passes R0 with the charm in place.
- **Swing:** `Pendulum` drives the swing from `lateral_g` and `longitudinal_g`.
- **Host side:** `Pendant` is what a host runs next to the active cluster.
- **CH2 gate:** `swept_hull` and `check_lanes`.
- **Config:** three keys, all dropped with a warning when a value is bad.
  - `Charm`: per dash, on or off. Off by default.
  - `CharmStyle`: per dash, a charm id such as `SapphireDrop`, or a code `C1` to `C6`.
  - `CharmSwing`: `Full`, `Calm` or `Still`. `Calm` by default.

## Rules the code keeps

- **Swing:** the spec's damped pendulum, where ω = 2π · 1.1 Hz and θ* = atan(−a_lat / 1 g).
  - This is the kit's `Spring` exactly: it solves θ'' = ω²(θ* − θ) − 2ζωθ' in closed form for each frame's dt.
  - At the clamp, θ is held and its velocity set to zero, so it never bounces back.
  - Presets: Full is ζ 0.18 with a ±28° clamp; Calm (the default) is ζ 0.30 with ±18°; Still parks the charm at rest.
  - The fore and aft swing has its own state on the same spring. Braking swings the charm forward, which draws it up to 6% smaller; accelerating draws it up to 4% larger.
  - A 2D charm rocks up to ±6° about its ring, following the swing's speed.
  - The swing returns to rest on every frame the dash is hidden, paused or stale, so it always shows again at rest.
- **Cabin sign:** `ACCEL_X_CABIN_SIGN` and `ACCEL_Z_CABIN_SIGN` hold the sign of the cabin's G. Both are 1.0, following the kit's `Signals` convention, but the real game has not confirmed them. A long right-hand corner must swing the charm outward, to the left of the screen.
- **Drawing order and fade (CH7):** the host draws the charm right after the cluster's own draw, in the same painter and layout. It therefore takes the cluster's height, scale, pixel orbit, fade and OLED idle dim, and the OSD live view follows by itself. With the charm off, or with no lane, the pendant records nothing.
- **Colour and size (CH3, CH6):**
  - Cord, body and detail inks are neutral, blue, violet or brown tones.
  - No ink is red, amber or the dash's shift colour; a tint near the shift hue turns neutral.
  - No ink is lit, and none glows.
  - Every ink is under 7:1 on OLED black and above the near-black floor.
  - Cockpit: a 150 px cord and a 110 px charm. Hood: 90 px and 80 px.
- **Cord and shadow:** the cord is a straight 1 px anti-aliased segment. A 4 px soft shadow is drawn only when the dash says its lane hangs over hardware, never over OLED black.
- **Brand fob (C5):** it shows the host's already-loaded brand dial, with no second decode. Without one it shows the custom name engraved, at no less than the nano size; with neither, plain steel.
- **3D charms:** a 3D charm loads its sprite atlas from `assets/charms/<charm>/sprites.png` when present.
  - Layout: 36 yaw frames × 3 pitch rows, each frame 256 px. They are laid out 12 across and 9 down (3072 × 2304), because 36 across would pass 8192 px.
  - The layout and path are a proposal for Tools · Blender.
  - No sprites exist, and `SPRITES_APPROVED` is false, so every charm draws its 2D charm.
  - A 3D charm never shows in the hood view.
- **CH2 gate:** `cargo test -p fh6-clusters --test dash_gates charm_lane`.
  - A declared lane's swept hull covers the cord and the body at the clamp both ways, with the rock and the 4% growth. Grown by 24 px, it must not touch the dash's declared glance zones.
  - A lane declared without glance zones fails.
  - No dash declares glance zones yet; the gate shows them per dash as each lane is added.

## OSD

The Cluster tab has three rows after Housing: Charm (on or off), Charm style (only this dash's charms) and Charm swing (Full, Calm or Still). They show only when the edited view's dash is a fit "yes" and declares a lane for that view. Today that is no dash, so the rows never show.

The review states `preview-export --osd-state 21_charm_on` and `22_charm_picker` give one dash a stand-in lane through the preview-only override:
- `EditState::charm_override` for the rows
- `Pendant::with_declaration` for the live view

The overlay never sets the override.
