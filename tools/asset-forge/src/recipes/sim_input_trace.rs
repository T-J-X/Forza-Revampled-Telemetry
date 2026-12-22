//! SimInputTrace's bespoke assets (`assets/clusters/sim_input_trace/`, ledger
//! `assets/clusters/sim_input_trace/ASSETS.md`): the instrument's hardware, one plate per layout
//! (cockpit, hood, compact), and the light its lenses throw on that hardware. Built from the
//! reviewed boards (r5.1 and the compact layout, Lead · Design PASS on 2026-12-22;
//! `D:\FH6\dashes\sim_input_trace\boards\`, generators `src\r5.1\` and `src\compact\`).
//!
//! Order (ComfyUI first, Blender last):
//! - **Hard-coat macro (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of bead-blasted,
//!   type III hard-anodised aluminium, made neutral (luminance only, an even mean and spread) before
//!   Blender reads it. It is the colour, roughness and relief of every matt metal face: the rail,
//!   the rim, the compact carrier and the channel floor.
//! - **The plates (Blender, Cycles):** one scene per layout with true heights. In the cockpit and on
//!   the hood one sculpted frame of bead-blasted hard-coat anodise, matt and even, with no screws and
//!   no end cheeks: a rim round the instrument and a rail across it, under the rpm scale, with the
//!   rev channel milled into it, its edges diamond-cut, with a raised lip round the channel. The
//!   compact layout has no housing of its own (the car's cover plate stands round it), so its channel
//!   lies in a slim carrier. In the channel, on a coved floor: the rev thread (a half-round light
//!   pipe), sixteen smoked lens caps in black-chrome collars, the red-zone cap and the limiter fin.
//!   Under it: the trace window (etched, anti-reflection coated cover glass in a bevelled frame), the
//!   two pedal light bars in their slots (cockpit, compact) and the divider fin. The face between the
//!   parts is shading-free black, so the OLED stays off there. Lit as the film renders are
//!   (`film-grade-hardware`): real metal colours, one hard key, soft surrounds, exposed three stops
//!   down and graded back under the static highlight cap. Rendered at 2 px per 4K px at the three
//!   keys of [`SWING`], box-filtered to 1:1.
//! - **The light (Blender):** the same scenes with every studio light off and one lens, the red
//!   zone, the limiter fin, the thread and a pedal bar glowing, so the glow on the collars, the
//!   channel and the lips is the real spill of a lit cap on this metal. Each group has its own colour
//!   channel in a pass; the recipe cuts them out as neutral light sprites, which the cluster tints
//!   and adds.
//!
//! `cargo run --release -p asset-forge -- --masters sim_input_trace build --set sim_input_trace`
//! (hold the local lane's GPU lock). The macro and each scene are cached by their fingerprints.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Anchor, Frame};
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/sim_input_trace";
/// Render scale (image px per 4K px); the runtime files are box-filtered back to 1:1.
const MASTER_SCALE: usize = 2;
/// Cycles samples of every pass.
const SAMPLES: u32 = 256;

/// The pedal bars.
#[derive(Debug, Clone, Copy)]
struct Bars {
    /// Left edges of the brake and the throttle slot, and their width.
    x: [f32; 2],
    w: f32,
    /// How far the light bar stands off its slot's edges.
    inset: f32,
}

/// What holds a layout's rev channel.
#[derive(Debug, Clone, Copy)]
enum Body {
    /// One sculpted frame: the rim round the instrument (its outer corner radius) and the rail.
    Housing(f32),
    /// A slim carrier round the channel alone.
    Carrier,
}

/// The rev rule's small parts (px).
#[derive(Debug, Clone, Copy)]
struct Detail {
    /// Corner radius of a lens and of the channel.
    lens_r: f32,
    chan_r: f32,
    /// How far the channel runs past the thread and the red zone.
    pad: f32,
    /// The limiter fin: its centre past the red zone, its width, and how far it crosses the
    /// channel's lips.
    fin: [f32; 3],
    /// How much the red zone is lower than a lens, above and below.
    red_inset: f32,
    /// The caps' and collars' heights against the full layouts'.
    relief: f32,
    /// The trace frame's width.
    frame: f32,
}

/// Board `rule()`.
const FULL: Detail = Detail {
    lens_r: 3.5,
    chan_r: 6.0,
    pad: 8.0,
    fin: [5.0, 3.0, 4.0],
    red_inset: 3.0,
    relief: 1.0,
    frame: 4.0,
};

/// Board `compactRule()`.
const SMALL: Detail = Detail {
    lens_r: 5.0,
    chan_r: 9.0,
    pad: 10.0,
    fin: [7.5, 5.0, 5.0],
    red_inset: 4.0,
    relief: 1.2,
    frame: 5.0,
};

/// One layout: the board's `GEOM` entry (r5.1), in the board's own numbers (`y` is counted from
/// `oy` under the anchor).
#[derive(Debug, Clone, Copy)]
struct View {
    name: &'static str,
    anchor: Anchor,
    oy: f32,
    body: Body,
    /// The instrument's outline `x0, y0, x1, y1` (for the compact layout: round its hardware).
    house: [f32; 4],
    /// The metal round the channel, top and bottom. In a housing that is the rail: the scale strip
    /// lies above it, the face below (the shift caret hangs from its lower edge).
    rail: [f32; 2],
    /// The rev channel's top and bottom.
    chan: [f32; 2],
    /// The rev thread's ends and height.
    thread: [f32; 3],
    /// The first lens's left edge, the pitch and the lens size.
    lens_x0: f32,
    pitch: f32,
    lens: [f32; 2],
    /// The red zone's ends.
    red: [f32; 2],
    /// The trace window `x0, y0, x1, y1`.
    win: [f32; 4],
    bars: Option<Bars>,
    /// The divider fin's x.
    div: Option<f32>,
    detail: Detail,
}

/// Cockpit `[3]`: anchor (1920, 1835).
const COCKPIT: View = View {
    name: "cockpit",
    anchor: frame::COCKPIT,
    oy: 36.0,
    body: Body::Housing(20.0),
    house: [-712.0, -260.0, 712.0, 150.0],
    rail: [-220.0, -174.0],
    chan: [-212.0, -182.0],
    thread: [-700.0, 150.0, 14.0],
    lens_x0: 172.0,
    pitch: 29.0,
    lens: [22.0, 22.0],
    red: [640.0, 688.0],
    win: [-700.0, -112.0, 300.0, 58.0],
    bars: Some(Bars {
        x: [330.0, 378.0],
        w: 34.0,
        inset: 4.0,
    }),
    div: Some(446.0),
    detail: FULL,
};

/// Hood `[4]`: anchor (1920, 1760).
const HOOD: View = View {
    name: "hood",
    anchor: frame::HOOD,
    oy: 20.0,
    body: Body::Housing(18.0),
    house: [-872.0, -214.0, 872.0, 124.0],
    rail: [-174.0, -134.0],
    chan: [-168.0, -140.0],
    thread: [-860.0, 380.0, 12.0],
    lens_x0: 398.0,
    pitch: 24.5,
    lens: [18.5, 20.0],
    red: [790.0, 846.0],
    win: [-860.0, -70.0, 640.0, 40.0],
    bars: None,
    div: Some(656.0),
    detail: FULL,
};

/// The compact layout inside a car's own binnacle: 1200 x 540 local units round their centre
/// (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`), drawn at 0.43 to 0.90 of this size.
const COMPACT: View = View {
    name: "compact",
    anchor: Anchor {
        screen: [1920.0, 1835.0],
        envelope: [-600.0, -270.0, 1200.0, 540.0],
    },
    oy: 0.0,
    body: Body::Carrier,
    house: [-578.0, -256.0, 566.0, 130.0],
    rail: [-252.0, -200.0],
    chan: [-246.0, -206.0],
    thread: [-560.0, -150.0, 26.0],
    lens_x0: -126.0,
    pitch: 38.0,
    lens: [30.0, 30.0],
    red: [488.0, 548.0],
    win: [-560.0, -100.0, 190.0, 122.0],
    bars: Some(Bars {
        x: [222.0, 292.0],
        w: 52.0,
        inset: 7.0,
    }),
    div: None,
    detail: SMALL,
};

/// Every layout, in the order it is rendered.
const VIEWS: [View; 3] = [COCKPIT, HOOD, COMPACT];

/// Lenses in the row.
const LENSES: usize = 16;
/// The divider's top above the window and its bottom above the outline's (board `frame()`).
const DIV_TOP: f32 = 40.0;
const DIV_BOTTOM: f32 = 14.0;
/// The plate's margin round the outline.
const MARGIN: f32 = 8.0;

/// Heights (px, the rail's face at [`LAND_Z`]).
const LAND_Z: f32 = 6.0;
const FLOOR_Z: f32 = -3.0;
const FACE_Z: f32 = -8.0;
const GLASS_Z: f32 = -1.0;
/// The rim's width, its outer diamond cut, the raised lip round the channel (width, rise) and the
/// cut along the face opening.
const RIM: f32 = 4.0;
const CUT: f32 = 1.2;
const LIP: [f32; 2] = [1.3, 0.7];
const INNER_CUT: f32 = 0.8;
/// The compact carrier's width round its channel.
const CARRIER: f32 = 4.0;
/// Mesh step of the sculpted frame and the caps (film skill: 0.35 px at cut edges).
const STEP: f32 = 0.35;

/// The macro: size, one deviation of the neutral copy (sRGB-encoded units), the window (radius,
/// texels) its mean and spread are evened out over, and one repeat on the metal (local px). At
/// 341 px a 4K px holds 12 texels, so the blasted pits come out one to two px across.
const TEXTURE_SIZE: usize = 4096;
const TEXTURE_SPREAD: f32 = 0.08;
const TEXTURE_WINDOW: usize = 48;
const BODY_TILE: f32 = 341.0;
/// Version of the neutral copy; a change here re-renders the scenes that read it.
const TEXTURE_VERSION: &[u8] = b"sim_input_trace neutral hard coat v1";

/// The ComfyUI macro. The prompt names only the surface finish.
const HARD_COAT: Recipe = Recipe {
    name: "sim_input_trace_hard_coat",
    prompt: "extreme macro photograph of bead blasted hard anodised aluminium, dense matte oxide \
             surface, fine uniform grain of tiny round overlapping craters, a completely flat metal \
             surface filling the whole frame, top-down, even soft diffuse light, seamless tileable \
             texture, physically based material scan, neutral grey",
    negative: "machined lines, brushed streaks, scratches, dents, scuffs, screws, holes, edges, \
               corners, reflections, specular highlights, colour tint, rust, corrosion, dust, \
               fingerprints, fabric, leather pores, carbon weave, gradient, cracks, grid",
    seed: 590_031,
};

/// The studio's lights (see [`studio`]): the hard key, the share of the hero rig's rim and kick
/// strips that is kept (they are narrow, so at full power every collar shows a flat white dot), the
/// overhead pair, each of the four surrounds, and the studio world for the round parts.
const KEY: f32 = 1.2;
const STRIPS: f32 = 0.10;
const SKY: f32 = 0.04;
const POOL: f32 = 0.06;
const SURROUND: f32 = 0.20;
const HDRI: f32 = 0.04;
/// The studio is exposed this many stops down, so no highlight clips in the 16-bit master.
const STOPS: f32 = -3.0;
/// The grade: full exposure times this, then highlights ease from the knee towards the ceiling, so
/// no baked pixel passes the static highlight cap (0.35).
const EXPOSURE: f32 = 0.5;
const KNEE: f32 = 0.12;
const CEILING: f32 = 0.33;
/// What the build refuses: the plate's lit metal (above [`LIT_FLOOR`]) at its 95th percentile, its
/// brightest pixel, and the trace glass at its 99th percentile (it must read as OLED black).
const LIMIT_P95: f32 = 0.20;
const LIMIT_MAX: f32 = 0.35;
const LIMIT_GLASS: f32 = 0.004;
const LIT_FLOOR: f32 = 0.01;

/// The light sprites: how far the spill runs round a lens or a bar inside its sprite (px), and the
/// emission of a lit cap at its crest, before the hot spot.
const SPILL: f32 = 24.0;
const GLOW: f32 = 1.0;
/// Clear px between the atlas's sprites (mips and filtering never mix two).
const GUTTER: usize = 8;

// The board's numbers fit together (checked when the crate compiles).
const _: () = {
    let mut i = 0;
    while i < VIEWS.len() {
        let v = VIEWS[i];
        let d = v.detail;
        let [ex, ey, ew, eh] = v.anchor.envelope;
        assert!(v.house[0] - MARGIN >= ex && v.house[2] + MARGIN <= ex + ew);
        assert!(v.house[1] - MARGIN + v.oy >= ey && v.house[3] + MARGIN + v.oy <= ey + eh);
        // The channel leaves the metal's width at both ends, and the lens row ends before the red
        // zone.
        assert!(v.thread[0] - d.pad - v.house[0] >= RIM && v.house[2] - v.red[1] - d.pad >= RIM);
        assert!(v.lens_x0 + v.pitch * (LENSES - 1) as f32 + v.lens[0] < v.red[0]);
        assert!(v.thread[1] < v.lens_x0);
        assert!(v.lens[1] < v.chan[1] - v.chan[0]);
        // The fin stays on the metal.
        assert!(v.chan[0] - d.fin[2] > v.rail[0] && v.chan[1] + d.fin[2] < v.rail[1]);
        assert!(v.win[1] - d.frame > v.rail[1] && v.win[3] + d.frame < v.house[3]);
        if let Some(x) = v.div {
            assert!(v.win[2] < x);
        }
        match v.body {
            // The rail keeps a land on both sides of the channel, and the scale strip has room above.
            Body::Housing(r) => {
                assert!(v.rail[1] - v.chan[1] > LIP[0] + INNER_CUT + 2.0);
                assert!(v.chan[0] - v.rail[0] > LIP[0] + INNER_CUT + 2.0);
                assert!(v.rail[0] - v.house[1] - RIM > 24.0 && r > RIM);
            }
            Body::Carrier => {
                assert!(v.rail[1] - v.chan[1] > CARRIER && v.chan[0] - v.rail[0] > CARRIER);
            }
        }
        i += 1;
    }
    assert!(KNEE < CEILING && CEILING < LIMIT_MAX);
    assert!(CUT + LIP[0] < RIM && CUT + LIP[0] < CARRIER);
};

/// bpy added to the hero script before it builds the scene: the hard-coated metal, the etched cover
/// glass and a lit cap. It uses the hero script's helpers and registers in `BUILDERS`.
const BPY_MATERIALS: &str = r#"
def mat_sit_hardcoat(d):
    # Hard-anodised metal: the neutral ComfyUI macro (mean 0.5, one deviation = 'spread') varies the
    # colour and the roughness and gives a faint bump, flat in object space, one repeat per 'tile_px'.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    c = d['color']
    setin(bs, 'Metallic', 1.0)
    tex = d.get('texture')
    if not (tex and os.path.isfile(tex)):
        raise RuntimeError('sit_hardcoat: texture missing: %s' % tex)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    im.image = bpy.data.images.load(tex, check_existing=True)
    im.image.colorspace_settings.name = 'Non-Color'
    tile = float(d['tile_px'])
    lk(nt, vec3(nt, M(nt, 'DIVIDE', x, tile), M(nt, 'DIVIDE', y, tile), 0.0), im.inputs['Vector'])
    bw = node(nt, 'ShaderNodeRGBToBW')
    lk(nt, im.outputs['Color'], bw.inputs[0])
    h = bw.outputs[0]
    zs = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', h, 0.5), float(d['spread']))
    k = M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', zs, float(d['color_sd']), 1.0), 0.0)
    lk(nt, vec3(nt, M(nt, 'MULTIPLY', k, float(c[0])), M(nt, 'MULTIPLY', k, float(c[1])), M(nt, 'MULTIPLY', k, float(c[2]))), bs.inputs['Base Color'])
    rr = M(nt, 'MULTIPLY_ADD', zs, float(d['rough_sd']), float(d['rough']))
    lk(nt, M(nt, 'MINIMUM', M(nt, 'MAXIMUM', rr, 0.05), 1.0), bs.inputs['Roughness'])
    bump(nt, bs, h, float(d['bump']), float(d['bump_px']))
    if d.get('aniso', 0.0) > 0:
        setin(bs, 'Anisotropic', float(d['aniso']))
        lk(nt, vec3(nt, 1.0, 0.0, 0.0), bs.inputs['Tangent'])
    return m

def mat_sit_etched(d):
    # Etched, anti-reflection coated cover glass over an unlit panel: a dark body, a rough surface
    # and the coating's small reflectance ('spec' scales the glass's own 4%).
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    setin(bs, 'Base Color', d['color'])
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Specular IOR Level', float(d['spec']))
    g = noise(nt, vec3(nt, x, y, 0.0), 1.0 / float(d['grain']), 3.0)
    lk(nt, M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', g, 0.5), 0.12, float(d['rough'])), bs.inputs['Roughness'])
    bump(nt, bs, g, 0.25, 0.4)
    return m

def mat_sit_light(d):
    # A lit cap: light from inside the diffuser, dimmer where the surface turns away ('edge' at a
    # right angle), with a hot spot over the die ('hot' times brighter, 'spot' px wide and high).
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    setin(bs, 'Base Color', (0.02, 0.02, 0.02))
    setin(bs, 'Roughness', 0.3)
    geo = node(nt, 'ShaderNodeNewGeometry')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Normal'], sp.inputs[0])
    up = M(nt, 'POWER', M(nt, 'MAXIMUM', sp.outputs['Z'], 0.0), float(d.get('power', 1.5)))
    e = float(d.get('edge', 0.3))
    s = M(nt, 'MULTIPLY_ADD', up, 1.0 - e, e)
    hot = float(d.get('hot', 0.0))
    if hot > 0:
        sx, sy = d['spot']
        qx, qy = M(nt, 'DIVIDE', x, float(sx)), M(nt, 'DIVIDE', y, float(sy))
        q = M(nt, 'ADD', M(nt, 'MULTIPLY', qx, qx), M(nt, 'MULTIPLY', qy, qy))
        s = M(nt, 'MULTIPLY', s, M(nt, 'MULTIPLY_ADD', M(nt, 'EXPONENT', M(nt, 'MULTIPLY', q, -1.0)), hot, 1.0))
    setin(bs, 'Emission Color', d['color'])
    lk(nt, M(nt, 'MULTIPLY', s, float(d['glow'])), bs.inputs['Emission Strength'])
    return m

BUILDERS['sit_hardcoat'] = mat_sit_hardcoat
BUILDERS['sit_etched'] = mat_sit_etched
BUILDERS['sit_light'] = mat_sit_light
"#;

/// Where [`BPY_MATERIALS`] goes in the hero script: just before it builds the materials.
const HERO_ANCHOR: &str = "sc = reset()\nfor d in P['materials']:";

/// What glows in a light pass: each group in one colour channel, everything else dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lit {
    /// The unlit plate under the studio.
    Off,
    /// Red: one lens in the middle of the row. Green: the red zone. Blue: the thread.
    First,
    /// Green: the limiter fin. Blue: the pedal bars.
    Second,
}

/// Which part a light material is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cap {
    Lens(usize),
    Red,
    Thread,
    Fin,
    Bar,
}

/// The lens that is lit in [`Lit::First`]: in the middle of the row, so its spill is a neighbour's.
const LIT_LENS: usize = 7;

impl View {
    /// The board's `y` in local px round the anchor.
    fn y(&self, dy: f32) -> f32 {
        dy + self.oy
    }

    /// A board rectangle in local px round the anchor.
    fn rect(&self, [x0, y0, x1, y1]: [f32; 4]) -> [f32; 4] {
        [x0, self.y(y0), x1, self.y(y1)]
    }

    /// The plate `x, y, w, h`: the outline and [`MARGIN`] round it.
    fn plate(&self) -> [f32; 4] {
        let [x0, y0, x1, y1] = self.rect(self.house);
        [x0 - MARGIN, y0 - MARGIN, x1 - x0 + 2.0 * MARGIN, y1 - y0 + 2.0 * MARGIN]
    }

    /// The rev channel.
    fn channel(&self) -> [f32; 4] {
        self.rect([
            self.thread[0] - self.detail.pad,
            self.chan[0],
            self.red[1] + self.detail.pad,
            self.chan[1],
        ])
    }

    /// The channel's centre line.
    fn mid(&self) -> f32 {
        self.y((self.chan[0] + self.chan[1]) * 0.5)
    }

    /// The opening above the rail, where the cluster prints the rpm scale.
    fn strip(&self) -> [f32; 4] {
        let [x0, y0, x1, _] = self.rect(self.house);
        [x0 + RIM, y0 + RIM, x1 - RIM, self.y(self.rail[0])]
    }

    /// The opening of the face under the rail.
    fn opening(&self) -> [f32; 4] {
        let [x0, _, x1, y1] = self.rect(self.house);
        [x0 + RIM, self.y(self.rail[1]), x1 - RIM, y1 - RIM]
    }

    /// Lens `i`.
    fn lens_rect(&self, i: usize) -> [f32; 4] {
        let x = self.lens_x0 + i as f32 * self.pitch;
        let half = self.lens[1] * 0.5;
        [x, self.mid() - half, x + self.lens[0], self.mid() + half]
    }

    /// The rev thread.
    fn thread_rect(&self) -> [f32; 4] {
        let half = self.thread[2] * 0.5;
        [self.thread[0], self.mid() - half, self.thread[1], self.mid() + half]
    }

    /// The red-zone cap.
    fn red_rect(&self) -> [f32; 4] {
        let half = self.lens[1] * 0.5 - self.detail.red_inset;
        [self.red[0], self.mid() - half, self.red[1], self.mid() + half]
    }

    /// The limiter fin.
    fn fin_rect(&self) -> [f32; 4] {
        let [out, w, over] = self.detail.fin;
        let x = self.red[1] + out;
        [
            x - w * 0.5,
            self.y(self.chan[0]) - over,
            x + w * 0.5,
            self.y(self.chan[1]) + over,
        ]
    }

    /// The pedal slots and the light bar in each, brake first (not on the hood).
    fn slots(&self) -> Vec<([f32; 4], [f32; 4])> {
        let [_, y0, _, y1] = self.rect(self.win);
        let Some(b) = self.bars else {
            return Vec::new();
        };
        b.x.iter()
            .map(|&x| {
                let slot = [x, y0, x + b.w, y1];
                (slot, grow(slot, -b.inset))
            })
            .collect()
    }
}

/// A rectangle grown by `d` px on every side.
fn grow([x0, y0, x1, y1]: [f32; 4], d: f32) -> [f32; 4] {
    [x0 - d, y0 - d, x1 + d, y1 + d]
}

/// The rectangle as an outline with corner radius `r`.
fn rounded([x0, y0, x1, y1]: [f32; 4], r: f32) -> Outline {
    Outline::rrect((x0 + x1) * 0.5, (y0 + y1) * 0.5, x1 - x0, y1 - y0, r, 12)
}

/// Signed distance from `(x, y)` to a rounded rectangle, positive inside. `radii` run clockwise from
/// the top left.
fn inside([x0, y0, x1, y1]: [f32; 4], radii: [f32; 4], x: f32, y: f32) -> f32 {
    let (px, py) = (x - (x0 + x1) * 0.5, y - (y0 + y1) * 0.5);
    let r = match (px < 0.0, py < 0.0) {
        (true, true) => radii[0],
        (false, true) => radii[1],
        (false, false) => radii[2],
        (true, false) => radii[3],
    };
    let qx = px.abs() - (x1 - x0) * 0.5 + r;
    let qy = py.abs() - (y1 - y0) * 0.5 + r;
    r - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0)
}

/// How high a rounded edge of radius `r` stands `d` px in from its border (0 at the border).
fn round_over(d: f32, r: f32) -> f32 {
    let u = (r - d).clamp(0.0, r);
    (r * r - u * u).max(0.0).sqrt()
}

/// A sculpted body: the area of `bounds` where `field` (px to the nearest border, positive inside)
/// is positive, its top at `height(x, y, d)`, its borders walled down to `floor`. `slot` picks the
/// material; walls take slot 2. Cells on the border are clipped to it, so outlines and openings are
/// smooth and the openings are real holes (after `bugatti_tourbillon::cast`).
fn cast(
    bounds: [f32; 4],
    step: f32,
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32, f32, f32) -> u8,
) -> Mesh {
    let [x0, y0, x1, y1] = bounds;
    let (nx, ny) = (((x1 - x0) / step).ceil() as usize, ((y1 - y0) / step).ceil() as usize);
    let at = |i: usize, j: usize| [x0 + i as f32 * step, y0 + j as f32 * step];
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let d: Vec<f32> = (0..(nx + 1) * (ny + 1))
        .map(|k| {
            let [x, y] = at(k % (nx + 1), k / (nx + 1));
            field(x, y)
        })
        .collect();
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    // A vertex is a grid corner (a, a) or a border crossing on the grid edge (a, b), a < b.
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never smears the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if c.iter().all(|&(a, b)| d[id(a, b)] <= 0.0) {
                continue;
            }
            let mut poly: Vec<(u32, bool)> = Vec::with_capacity(6);
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                let (dp, dq) = (d[ip], d[iq]);
                let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                if dp > 0.0 {
                    let v = *index.entry((ip, ip)).or_insert_with(|| {
                        mesh.verts.push([pp[0], pp[1], height(pp[0], pp[1], dp)]);
                        (mesh.verts.len() - 1) as u32
                    });
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                    let (x, y) = (pp[0] + (pq[0] - pp[0]) * t, pp[1] + (pq[1] - pp[1]) * t);
                    let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                        mesh.verts.push([x, y, height(x, y, 0.0)]);
                        (mesh.verts.len() - 1) as u32
                    });
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let [mx, my] = [x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step];
            let m = slot(mx, my, field(mx, my).max(0.0));
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = mesh.verts[v as usize];
                            mesh.verts.push([x, y, z]);
                            mesh.verts.push([x, y, floor]);
                            [(mesh.verts.len() - 2) as u32, (mesh.verts.len() - 1) as u32]
                        })
                    };
                    let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                    mesh.faces.push(vec![ta, tb, wb, wa]);
                    mesh.mats.push(2);
                }
            }
            // Blender's y points up, so the order turns round.
            mesh.faces.push(poly.iter().rev().map(|v| v.0).collect());
            mesh.mats.push(m);
        }
    }
    mesh
}

/// One band of a moulding: `(inset, z)` points in px, smooth inside the band and sharp where two
/// bands meet, in material slot `slot`.
struct Band {
    slot: u8,
    points: Vec<[f32; 2]>,
}

impl Band {
    fn new(slot: u8, points: &[[f32; 2]]) -> Self {
        Self {
            slot,
            points: points.to_vec(),
        }
    }
}

/// The rounded rectangle `rect` inset by `d` px, always with the same number of points, so the rings
/// of a moulding pair up. Past its radius a corner is sharp.
fn ring([x0, y0, x1, y1]: [f32; 4], r: f32, d: f32) -> Vec<[f32; 2]> {
    const SEGS: usize = 20;
    let d = d.min((x1 - x0).min(y1 - y0) * 0.5 - 0.01);
    let (c, rr) = (r.max(d), (r - d).max(0.0));
    let mut out = Vec::with_capacity(4 * (SEGS + 1));
    for (cx, cy, a0) in [
        (x1 - c, y1 - c, 0.0_f32),
        (x0 + c, y1 - c, 90.0),
        (x0 + c, y0 + c, 180.0),
        (x1 - c, y0 + c, 270.0),
    ] {
        for i in 0..=SEGS {
            let a = (a0 + 90.0 * i as f32 / SEGS as f32).to_radians();
            out.push([cx + rr * a.cos(), cy + rr * a.sin()]);
        }
    }
    out
}

/// `bands` swept round the rounded rectangle `rect`; `floor` closes the last ring at `(inset, z)`
/// with a flat face in its slot.
fn moulding(rect: [f32; 4], r: f32, bands: &[Band], floor: Option<([f32; 2], u8)>) -> Mesh {
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for band in bands {
        let first = mesh.verts.len();
        let n = ring(rect, r, 0.0).len();
        for &[d, z] in &band.points {
            mesh.verts.extend(ring(rect, r, d).into_iter().map(|p| [p[0], p[1], z]));
        }
        let at = |k: usize, i: usize| (first + k * n + i % n) as u32;
        for k in 0..band.points.len().saturating_sub(1) {
            for i in 0..n {
                mesh.faces
                    .push(vec![at(k, i + 1), at(k, i), at(k + 1, i), at(k + 1, i + 1)]);
                mesh.mats.push(band.slot);
            }
        }
    }
    if let Some(([d, z], slot)) = floor {
        let first = mesh.verts.len();
        let points = ring(rect, r, d);
        let n = points.len();
        mesh.verts.extend(points.into_iter().map(|p| [p[0], p[1], z]));
        mesh.faces.push((0..n).rev().map(|i| (first + i) as u32).collect());
        mesh.mats.push(slot);
    }
    mesh
}

/// The plate's materials.
mod m {
    use super::{mat, metal, Cap, Lit, Mat, BODY_TILE, GLOW, LIT_LENS, TEXTURE_SPREAD};

    /// Hard-coated metal of reflectance `color`, its grain from the macro `texture`.
    fn hard_coat(name: &str, texture: &str, color: [f32; 3], rough: f32) -> Mat {
        Mat::new("sit_hardcoat", name)
            .color(color)
            .rough(rough)
            .set("texture", texture)
            .set("tile_px", BODY_TILE)
            .set("spread", TEXTURE_SPREAD)
            .set("color_sd", 0.10)
            .set("rough_sd", 0.04)
            .set("bump", 0.12)
            .set("bump_px", 0.5)
    }
    /// The metal's faces: bead-blasted hard-coat anodise, matt and even.
    pub fn land(texture: &str) -> Mat {
        hard_coat("bead_blasted_hard_coat", texture, [0.090, 0.090, 0.094], 0.46)
    }
    /// The channel's milled floor: the same metal, darker and rougher, drawn along the rail.
    pub fn floor(texture: &str) -> Mat {
        hard_coat("channel_floor", texture, [0.040, 0.041, 0.046], 0.44).set("aniso", 0.5)
    }
    /// The diamond-cut edges and the channel's lip: bare metal under the coat, polished.
    pub fn cut() -> Mat {
        mat::polished([0.42, 0.425, 0.45]).rough(0.16).named("diamond_cut")
    }
    /// A lens collar and the window frames' faces: black chrome.
    pub fn chrome() -> Mat {
        mat::polished(metal::BLACK_CHROME).rough(0.20).named("black_chrome")
    }
    /// Walls and shadow gaps.
    pub fn wall() -> Mat {
        mat::matte([0.010, 0.010, 0.012]).set("spec", 0.0).named("wall")
    }
    /// The face between the parts: no shading at all, so the OLED is off there.
    pub fn black() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("oled_black")
    }
    /// The trace window's cover: etched, with an anti-reflection coating (about 0.5%).
    pub fn etched() -> Mat {
        Mat::new("sit_etched", "etched_cover")
            .color([0.0010, 0.0011, 0.0012])
            .rough(0.34)
            .set("spec", 0.0625)
            .set("grain", 2.0)
    }
    /// An unlit smoked cap: dark polycarbonate under a satin clear coat. A glossier coat shows the
    /// same crossed strip lights on all sixteen.
    fn smoked() -> Mat {
        Mat::new("dielectric", "smoked_cap")
            .color([0.010, 0.010, 0.0115])
            .rough(0.45)
            .set("coat", 1.0)
            .set("coat_rough", 0.28)
    }
    /// The cap `cap` in the pass `lit`: glowing in its group's channel, else smoked.
    pub fn cap(cap: Cap, lit: Lit, size: [f32; 2]) -> Mat {
        let glow = |name: &str, channel: usize, hot: f32, edge: f32| {
            let mut c = [0.0_f32; 3];
            c[channel] = 1.0;
            Mat::new("sit_light", name)
                .color(c)
                .set("glow", GLOW)
                .set("hot", hot)
                .set("edge", edge)
                .set("spot", serde_json::json!([size[0] * 0.30, size[1] * 0.30]))
        };
        match (cap, lit) {
            (Cap::Lens(i), Lit::First) if i == LIT_LENS => glow("lit_lens", 0, 1.4, 0.25),
            (Cap::Red, Lit::First) => glow("lit_red", 1, 0.8, 0.25),
            (Cap::Thread, Lit::First) => glow("lit_thread", 2, 0.0, 0.2),
            (Cap::Fin, Lit::Second) => glow("lit_fin", 1, 0.0, 0.5),
            (Cap::Bar, Lit::Second) => glow("lit_bar", 2, 0.0, 0.35),
            _ => smoked(),
        }
    }
}

/// A smoked cap over `rect`: a rounded edge and a shallow crown, its foot at `z`, `rise` px high at
/// the edge's shoulder and `crown` px more in the middle.
fn cap_part(name: &str, rect: [f32; 4], r: f32, z: f32, rise: f32, crown: f32, mat: Mat) -> Part {
    let c = [(rect[0] + rect[2]) * 0.5, (rect[1] + rect[3]) * 0.5];
    let local = [rect[0] - c[0], rect[1] - c[1], rect[2] - c[0], rect[3] - c[1]];
    let mesh = cast(
        grow(local, STEP),
        STEP,
        0.0,
        |x, y| inside(local, [r; 4], x, y),
        |x, y, d| {
            let (u, v) = (x / local[2], y / local[3]);
            rise + round_over(d, 2.0) - 2.0 + crown * (1.0 - u * u).max(0.0) * (1.0 - v * v).max(0.0)
        },
        |_, _, _| 0,
    );
    Part::mesh(name, c, z, mesh, vec![mat.clone(), mat, m::wall()])
}

/// A bevelled frame round `rect` (the opening), `w` px wide and `h` px tall over `z`: an outer cut, a
/// flat face and an inner bevel down to the opening.
fn frame_part(name: &str, rect: [f32; 4], r: f32, z: f32, w: f32, h: f32) -> Part {
    let mesh = moulding(
        grow(rect, w),
        r + w,
        &[
            Band::new(2, &[[0.0, FACE_Z - z], [0.0, h - 0.7]]),
            Band::new(1, &[[0.0, h - 0.7], [0.7, h]]),
            Band::new(0, &[[0.7, h], [w * 0.55, h]]),
            Band::new(1, &[[w * 0.55, h], [w, h - w * 0.45]]),
            Band::new(2, &[[w, h - w * 0.45], [w, FACE_Z - z]]),
        ],
        None,
    );
    Part::mesh(name, [0.0, 0.0], z, mesh, vec![m::chrome(), m::cut(), m::wall()])
}

/// The sculpted frame: rim and rail in one piece, `r` its outer corner radius, with the channel, the
/// scale strip and the face cut through.
fn housing(v: &View, r: f32, texture: &str) -> Part {
    let (house, channel) = (v.rect(v.house), v.channel());
    let (strip, opening) = (v.strip(), v.opening());
    let edge = |x: f32, y: f32| inside(house, [r; 4], x, y);
    let chan = |x: f32, y: f32| -inside(channel, [v.detail.chan_r; 4], x, y);
    let (low, tight) = (r - RIM, 3.0);
    let open = |x: f32, y: f32| {
        let above = inside(strip, [low, low, tight, tight], x, y);
        let below = inside(opening, [tight, tight, low, low], x, y);
        -above.max(below)
    };
    let body = cast(
        grow(house, STEP),
        STEP,
        FACE_Z,
        |x, y| edge(x, y).min(chan(x, y)).min(open(x, y)),
        |x, y, _| {
            let (e, c, o) = (edge(x, y).max(0.0), chan(x, y).max(0.0), open(x, y).max(0.0));
            // The lip stands proud of the rail: its inner side is cut, its outer side steps down.
            let lip = LIP[1] * (1.0 - img::smoothstep(LIP[0], LIP[0] + STEP, c)) - (0.5 - c).max(0.0);
            LAND_Z - (CUT - e).max(0.0) - (INNER_CUT - o).max(0.0) + lip
        },
        |x, y, _| u8::from(edge(x, y) < CUT || open(x, y) < INNER_CUT || chan(x, y) < LIP[0]),
    );
    Part::mesh(
        "frame",
        [0.0, 0.0],
        0.0,
        body,
        vec![m::land(texture), m::cut(), m::wall()],
    )
}

/// The compact layout's carrier: a slim ring of the same metal round the channel, with the same cut
/// edge and lip.
fn carrier(v: &View, texture: &str) -> Part {
    let (lip, top) = (CARRIER - LIP[0], LAND_Z + LIP[1]);
    let mesh = moulding(
        grow(v.channel(), CARRIER),
        v.detail.chan_r + CARRIER,
        &[
            Band::new(2, &[[0.0, FACE_Z], [0.0, LAND_Z - CUT]]),
            Band::new(1, &[[0.0, LAND_Z - CUT], [CUT, LAND_Z]]),
            Band::new(0, &[[CUT, LAND_Z], [lip, LAND_Z]]),
            Band::new(
                1,
                &[
                    [lip, LAND_Z],
                    [lip + 0.2, top],
                    [CARRIER - 0.5, top],
                    [CARRIER, top - 0.5],
                ],
            ),
        ],
        None,
    );
    Part::mesh(
        "carrier",
        [0.0, 0.0],
        0.0,
        mesh,
        vec![m::land(texture), m::cut(), m::wall()],
    )
}

/// A black-chrome collar round a cap on the channel's floor, `relief` times the full layouts'
/// height.
fn collar(name: &str, cap: [f32; 4], r: f32, relief: f32) -> Part {
    let [foot, top, inner] = [2.8, 3.2, 2.4].map(|z| z * relief);
    let mesh = moulding(
        grow(cap, 1.9),
        r + 1.9,
        &[
            Band::new(1, &[[0.0, 0.0], [0.0, foot]]),
            Band::new(0, &[[0.0, foot], [0.4, top], [1.1, top], [1.6, inner]]),
            Band::new(1, &[[1.6, inner], [1.6, 0.0]]),
        ],
        None,
    );
    Part::mesh(name, [0.0, 0.0], FLOOR_Z, mesh, vec![m::chrome(), m::wall()])
}

/// The hardware of `v`: the unlit plate under the studio, or a light pass.
fn scene(v: &View, lit: Lit, texture: &Path) -> Scene {
    let [px, py, pw, ph] = v.plate();
    let tag = match lit {
        Lit::Off => "plate",
        Lit::First => "light_1",
        Lit::Second => "light_2",
    };
    let mut s = Scene::new(
        &format!("sim_input_trace_{}_{tag}", v.name),
        Frame::rect(px, py, pw, ph).scaled(MASTER_SCALE as f32),
    );
    s.samples = SAMPLES;
    s.passes = Passes {
        swing: lit == Lit::Off,
        ..Passes::BEAUTY
    };
    s.rig = if lit == Lit::Off {
        studio(&s.frame)
    } else {
        dark(&s.rig)
    };

    let texture = texture.to_string_lossy();
    let (d, channel) = (v.detail, v.channel());

    // The face: off. Then the metal round the channel.
    let (cut, r) = match v.body {
        Body::Housing(r) => (CUT, r - CUT),
        Body::Carrier => (0.0, MARGIN),
    };
    s.add(Part::extrude(
        "face",
        rounded(grow(v.rect(v.house), -cut), r),
        FACE_Z - 1.0,
        1.0,
        0.0,
        m::black(),
    ));
    s.add(match v.body {
        Body::Housing(r) => housing(v, r, &texture),
        Body::Carrier => carrier(v, &texture),
    });

    // The channel: a wall, a cove and the milled floor.
    let cove: Vec<[f32; 2]> = (0..=8)
        .map(|k| {
            let a = core::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
            [0.25 + 3.0 * (1.0 - a.cos()), FLOOR_Z + 3.0 * (1.0 - a.sin())]
        })
        .collect();
    let foot = cove.last().copied().unwrap_or([3.25, FLOOR_Z]);
    s.add(Part::mesh(
        "channel",
        [0.0, 0.0],
        0.0,
        moulding(
            channel,
            d.chan_r,
            &[
                Band::new(1, &[[0.0, LAND_Z], [0.25, FLOOR_Z + 3.0]]),
                Band { slot: 0, points: cove },
            ],
            Some((foot, 0)),
        ),
        vec![m::floor(&texture), m::wall()],
    ));

    // The thread: a half-round light pipe.
    let thread = v.thread_rect();
    let r = v.thread[2] * 0.5;
    let round: Vec<[f32; 2]> = (0..=14)
        .map(|k| {
            let a = core::f32::consts::FRAC_PI_2 * k as f32 / 14.0;
            [(r - 0.02) * (1.0 - a.cos()), (r * 0.8).min(8.0) * a.sin()]
        })
        .collect();
    s.add(Part::mesh(
        "thread",
        [0.0, 0.0],
        FLOOR_Z,
        moulding(thread, r, &[Band { slot: 0, points: round }], None),
        vec![m::cap(Cap::Thread, lit, [r, r])],
    ));

    // The sixteen lenses in their collars.
    for i in 0..LENSES {
        let l = v.lens_rect(i);
        s.add(collar(&format!("collar_{i:02}"), l, d.lens_r, d.relief));
        s.add(cap_part(
            &format!("lens_{i:02}"),
            l,
            d.lens_r,
            FLOOR_Z,
            5.6 * d.relief,
            1.6 * d.relief,
            m::cap(Cap::Lens(i), lit, v.lens),
        ));
    }

    // The red zone's cap in its collar, and the limiter fin across the channel.
    let (red, red_r) = (v.red_rect(), d.lens_r - 0.5);
    s.add(collar("red_collar", red, red_r, d.relief));
    s.add(cap_part(
        "red_zone",
        red,
        red_r,
        FLOOR_Z,
        5.0 * d.relief,
        1.2 * d.relief,
        m::cap(Cap::Red, lit, [red[2] - red[0], red[3] - red[1]]),
    ));
    let fin_w = d.fin[1];
    s.add(Part::extrude(
        "limiter_fin",
        rounded(v.fin_rect(), fin_w * 0.5),
        FLOOR_Z,
        LAND_Z - FLOOR_Z + 2.0,
        1.0,
        m::cap(Cap::Fin, lit, [fin_w, fin_w]),
    ));

    // The trace window: etched cover glass in its frame.
    let win = v.rect(v.win);
    s.add(Part::extrude(
        "trace_glass",
        rounded(grow(win, 0.6), 1.6),
        GLASS_Z - 1.0,
        1.0,
        0.0,
        m::etched(),
    ));
    s.add(frame_part("trace_frame", win, 1.0, GLASS_Z, d.frame, 2.6));

    // The pedal bars in their slots.
    for (i, (slot, bar)) in v.slots().into_iter().enumerate() {
        let name = format!("pedal_frame_{i}");
        s.add(frame_part(&name, slot, 2.4, GLASS_Z, d.frame * 0.6, 2.2));
        let half = (bar[2] - bar[0]) * 0.5;
        let c = [(bar[0] + bar[2]) * 0.5, (bar[1] + bar[3]) * 0.5];
        let local = [bar[0] - c[0], bar[1] - c[1], bar[2] - c[0], bar[3] - c[1]];
        let rod = cast(
            grow(local, STEP),
            STEP,
            0.0,
            |x, y| inside(local, [1.5; 4], x, y),
            |x, _, d| 3.0 * (1.0 - (x / half).powi(2) * 0.96).max(0.0).sqrt() + round_over(d, 1.0),
            |_, _, _| 0,
        );
        let mat = m::cap(Cap::Bar, lit, [half, half]);
        s.add(Part::mesh(
            &format!("pedal_bar_{i}"),
            c,
            FACE_Z + 1.5,
            rod,
            vec![mat.clone(), mat, m::wall()],
        ));
    }

    // The divider between the traces and the gear.
    if let Some(x) = v.div {
        let fin = [x - 0.8, v.y(v.win[1] - DIV_TOP), x + 0.8, v.y(v.house[3] - DIV_BOTTOM)];
        s.add(Part::extrude(
            "divider",
            rounded(fin, 0.8),
            FACE_Z,
            8.0,
            0.6,
            m::chrome(),
        ));
    }
    s
}

/// The studio. A matt face seen from straight above mirrors a wide cone round the zenith, so one big
/// overhead softbox would turn the rail one even grey. Here a small one (`pool`) stands over the lens
/// row, so the light falls off along the rail towards its far end, over a faint `sky`. The hard key
/// and two weak strips draw the cut edges, and four soft lights round the horizon keep the edges on
/// the far side from falling to black. Exposed [`STOPS`] down.
fn studio(f: &Frame) -> Rig {
    let span = f.w.max(f.h);
    let [cx, cy] = f.centre();
    let mut r = Rig::hero(span, SWING[0]).at(cx, cy, 0.0);
    r.lights.retain(|l| matches!(l.name, "key" | "rim" | "kick"));
    for l in &mut r.lights {
        l.power = if l.name == "key" { KEY } else { l.power * STRIPS };
    }
    let soft = |name: &'static str, az: f32, el: f32, dist: f32, size: f32, power: f32| {
        Light::soft(name, az, el, span * dist, span * size, power)
    };
    r.lights.extend([
        soft("sky", SWING[0] + 20.0, 76.0, 2.0, 1.6, SKY),
        soft("pool", 0.0, 74.0, 1.2, 0.30, POOL),
        soft("cyc_n", -90.0, 30.0, 2.2, 1.3, SURROUND),
        soft("cyc_e", 0.0, 30.0, 2.2, 1.3, SURROUND),
        soft("cyc_s", 90.0, 30.0, 2.2, 1.3, SURROUND),
        soft("cyc_w", 180.0, 30.0, 2.2, 1.3, SURROUND),
    ]);
    r.hdri = HDRI;
    r.exposure = STOPS;
    r
}

/// No light but the caps' own.
fn dark(rest: &Rig) -> Rig {
    Rig {
        lights: Vec::new(),
        hdri: 0.0,
        exposure: STOPS,
        ..rest.clone()
    }
}

/// The hero script with [`BPY_MATERIALS`] added before it builds the scene.
fn script() -> Result<String> {
    let hero = crate::hero::bpy::HERO;
    if hero.matches(HERO_ANCHOR).count() != 1 {
        return Err(tool_err(
            "sim_input_trace",
            "the hero bpy changed: the point where the recipe adds its materials is gone",
        ));
    }
    Ok(hero.replacen(HERO_ANCHOR, &format!("{BPY_MATERIALS}\n{HERO_ANCHOR}"), 1))
}

/// Renders the scene's beauty passes into `out` with the hero script plus [`BPY_MATERIALS`], as
/// `Scene::render` does: skipped when the same scene was already rendered there (fingerprint of the
/// script and the parameters, which name the texture by its own fingerprint), retried once after a
/// failure. With `--masters` a cached render is copied to the masters folder too (a fresh one is
/// copied by `blender::run`). Returns the beauty files, rest key first.
fn render(scene: &Scene, paths: &Paths, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let source = script()?;
    let params = scene.to_json(out);
    let text = serde_json::to_string(&params).map_err(|e| tool_err("sim_input_trace", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let n = if scene.passes.swing { 1 + scene.swing.len() } else { 1 };
    let beauty: Vec<PathBuf> = (0..n).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && beauty.iter().all(|p| p.is_file());
    let name = format!("hero_{}", scene.name);
    if fresh {
        println!("  {name}: cached");
        if let Some(masters) = &paths.masters {
            let copied = crate::lane::sink_dir(masters, &name, out)?;
            println!(
                "  masters: {copied} file(s) from {name} copied to {}",
                masters.display()
            );
        }
    } else {
        println!("  blender {name}");
        if let Err(first) = crate::blender::run(paths, &name, &source, &params) {
            eprintln!("  {name}: retrying once after: {first}");
            std::thread::sleep(std::time::Duration::from_secs(20));
            crate::blender::run(paths, &name, &source, &params)?;
        }
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    Ok(beauty)
}

/// Highlights ease from [`KNEE`] towards [`CEILING`] and never reach it.
fn ease_highlight(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let span = CEILING - KNEE;
    KNEE + span * (1.0 - (-(y - KNEE) / span).exp())
}

/// Grades a studio master in place (straight alpha, sRGB-encoded): back up by [`STOPS`], to
/// [`EXPOSURE`], then the highlights under the cap. The hue is kept.
fn grade(im: &mut Img) {
    let c = im.c;
    if c < 3 {
        return;
    }
    let gain = 2f32.powf(-STOPS) * EXPOSURE;
    for px in im.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
        ];
        let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if y <= 0.0 {
            continue;
        }
        let k = ease_highlight(y * gain) / y;
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
}

/// What the build measures on a runtime plate (relative luminance over black).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Brightness {
    /// The lit metal's 95th percentile and its brightest pixel.
    p95: f32,
    max: f32,
    /// The trace glass's 99th percentile, 6 px inside its frame.
    glass_p99: f32,
    /// The metal's flat land round the channel: its 5th, 50th and 95th percentile. The first and the
    /// last lie well apart when the light falls off along it, and close together when it is one tone.
    land: [f32; 3],
}

/// Measures `im`, the 1:1 plate of `v` (straight alpha, sRGB).
fn brightness(im: &Img, v: &View) -> Brightness {
    let [px, py, ..] = v.plate();
    let glass = grow(v.rect(v.win), -6.0);
    let (mut metal, mut pane, mut land) = (Vec::new(), Vec::new(), Vec::new());
    for y in 0..im.h {
        for x in 0..im.w {
            let l = img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2)) * im.get(x, y, 3);
            let (lx, ly) = (px + x as f32 + 0.5, py + y as f32 + 0.5);
            if lx > glass[0] && lx < glass[2] && ly > glass[1] && ly < glass[3] {
                pane.push(l);
            } else if l > LIT_FLOOR {
                metal.push(l);
            }
            if on_land(v, lx, ly) {
                land.push(l);
            }
        }
    }
    Brightness {
        max: metal.iter().copied().fold(0.0, f32::max),
        p95: percentile(&mut metal, 0.95),
        glass_p99: percentile(&mut pane, 0.99),
        land: [0.05, 0.5, 0.95].map(|q| percentile(&mut land, q)),
    }
}

/// Whether local `(x, y)` lies on the metal's flat land round the channel, clear of its cut edges,
/// the lip and the limiter fin.
fn on_land(v: &View, x: f32, y: f32) -> bool {
    let out = -inside(v.channel(), [v.detail.chan_r; 4], x, y);
    let on_face = match v.body {
        Body::Housing(_) => {
            let [x0, x1] = [v.house[0] + RIM, v.house[2] - RIM];
            let rail = grow(v.rect([x0, v.rail[0], x1, v.rail[1]]), -1.5);
            out > LIP[0] + 0.7 && inside(rail, [0.0; 4], x, y) > 0.0
        }
        Body::Carrier => out > LIP[0] && out < CARRIER - CUT,
    };
    on_face && inside(v.fin_rect(), [0.0; 4], x, y) < -1.0
}

/// The `q` quantile of `v` (0 when empty).
fn percentile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[i.min(v.len() - 1)]
}

/// The neutral copy of the macro in `dir`, named by a fingerprint of its source and settings, so a
/// change re-renders the scenes that read it.
fn neutral_macro(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = crate::ctx::read(src)?;
    let fp = crate::ledger::fingerprint(&[
        TEXTURE_VERSION,
        &bytes,
        &TEXTURE_WINDOW.to_le_bytes(),
        &TEXTURE_SPREAD.to_le_bytes(),
    ]);
    let out = dir.join(format!(
        "sim_input_trace_hard_coat_neutral_{}.png",
        &fp[..12.min(fp.len())]
    ));
    if !out.is_file() {
        let neutral = img::neutral_luma(&img::load(src)?, TEXTURE_WINDOW, TEXTURE_SPREAD);
        img::save_png(&neutral, &out, true, false)?;
    }
    Ok(out)
}

/// One light sprite: where it lies on the plate (local px) and its light, 1 where the cap's crest
/// glows ([`GLOW`]).
struct Sprite {
    name: &'static str,
    what: &'static str,
    rect: [f32; 4],
    light: Img,
}

/// Cuts channel `ch` of a light pass (linear, in units of [`GLOW`]) over `rect` (local px).
fn cut_light(pass: &Img, v: &View, ch: usize, rect: [f32; 4]) -> Img {
    let [px, py, ..] = v.plate();
    let (x0, y0) = ((rect[0] - px).round() as usize, (rect[1] - py).round() as usize);
    let (w, h) = (
        (rect[2] - rect[0]).round() as usize,
        (rect[3] - rect[1]).round() as usize,
    );
    let gain = 2f32.powf(-STOPS) / GLOW;
    Img::from_fn(w, h, 1, |x, y| {
        let l = img::srgb_decode(pass.get(x0 + x, y0 + y, ch)) * gain;
        [l, 0.0, 0.0, 1.0]
    })
}

/// The light sprites of `v` from its two passes, each inside the plate: the spill of a cap in the
/// channel is cut at the rail's edges, where the metal ends.
fn sprites(v: &View, first: &Img, second: &Img) -> Vec<Sprite> {
    let rail = [v.y(v.rail[0]), v.y(v.rail[1])];
    let along = |r: [f32; 4], d: f32| [(r[0] - d).round(), rail[0], (r[2] + d).round(), rail[1]];
    let mut out = Vec::new();
    // A lens sprite is a whole number of px wide, so the row's lenses all sample it alike.
    let l = v.lens_rect(LIT_LENS);
    let lens = along(l, SPILL);
    let light = cut_light(first, v, 0, lens);
    out.push(Sprite {
        name: "lens",
        what: "a lit lens and its spill in the channel",
        rect: lens,
        light,
    });
    let red = along(v.red_rect(), SPILL.min(v.house[2] - v.red[1]));
    out.push(Sprite {
        name: "red",
        what: "the lit red zone and its spill",
        rect: red,
        light: cut_light(first, v, 1, red),
    });
    let fin = along(v.fin_rect(), 12.0);
    out.push(Sprite {
        name: "fin",
        what: "the lit limiter fin and its spill",
        rect: fin,
        light: cut_light(second, v, 1, fin),
    });
    let thread = along(v.thread_rect(), 12.0);
    out.push(Sprite {
        name: "thread",
        what: "the whole rev thread lit; the cluster clips it at the live rpm",
        rect: thread,
        light: cut_light(first, v, 2, thread),
    });
    if let Some((slot, _)) = v.slots().first() {
        let bar = grow(*slot, 6.0);
        out.push(Sprite {
            name: "bar",
            what: "a full pedal bar; the cluster clips it at the pedal's travel",
            rect: bar,
            light: cut_light(second, v, 2, bar),
        });
    }
    out
}

/// The light in two layers: the cap's colour (1 at the crest) and the white-hot core over it.
fn layers(light: &Img) -> [Img; 2] {
    let map = |f: fn(f32) -> f32| {
        Img::from_fn(light.w, light.h, 3, |x, y| {
            let v = img::srgb_encode(f(light.get(x, y, 0)).clamp(0.0, 1.0));
            [v, v, v, 1.0]
        })
    };
    [map(|l| l), map(|l| (l - 1.0) / 1.4)]
}

/// The atlas of `sprites`: one sprite per row, its colour layer left and its core right. Returns the
/// image and each sprite's `x, y, w, h` of the colour layer and the x of its core.
fn atlas(sprites: &[Sprite]) -> (Img, Vec<[usize; 5]>) {
    let w = sprites.iter().map(|s| 2 * s.light.w + 3 * GUTTER).max().unwrap_or(1);
    let h = sprites.iter().map(|s| s.light.h + GUTTER).sum::<usize>() + GUTTER;
    let mut im = Img::new(w, h, 3);
    let mut y = GUTTER;
    let mut spots = Vec::with_capacity(sprites.len());
    for s in sprites {
        let [body, core] = layers(&s.light);
        let core_x = 2 * GUTTER + s.light.w;
        im.paste(&body, GUTTER, y);
        im.paste(&core, core_x, y);
        spots.push([GUTTER, y, s.light.w, s.light.h, core_x]);
        y += s.light.h + GUTTER;
    }
    (im, spots)
}

/// Builds the macro, the plates and the light, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("sim_input_trace")?;
    let tex_dir = scratch.join("textures");
    std::fs::create_dir_all(&tex_dir).map_err(|e| io_err(&tex_dir, e))?;
    let mut rows: Vec<String> = Vec::new();
    let mut atlas_rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the hard-coat macro and its neutral copy.
    let sdxl = texture::make_texture(&ctx.paths, &HARD_COAT, TEXTURE_SIZE, &tex_dir)?;
    let neutral = neutral_macro(&sdxl, &tex_dir)?;
    masters.push((sdxl, "hard-coat macro (ComfyUI, seamless 4096 px)".into()));
    masters.push((
        neutral.clone(),
        "hard-coat macro made neutral (luminance only, mid-grey mean, fixed spread): the file Blender reads".into(),
    ));
    if let Some(dir) = &ctx.paths.masters {
        for (path, _) in &masters {
            copy_master(dir, "comfyui", path)?;
        }
    }
    rows.push(format!(
        "| (no runtime file: rendered into the plates) | seamless hard-anodised metal | {TEXTURE_SIZE}x{TEXTURE_SIZE} | master | comfyui:sim_input_trace::HARD_COAT (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\", then neutral (luminance, mean 0.5, deviation {TEXTURE_SPREAD} over a {TEXTURE_WINDOW} px window) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the colour, roughness and relief of the rail, the rim and the channel floor (one repeat per {BODY_TILE} px). Master `{file}` |",
        seed = HARD_COAT.seed,
        prompt = squash(HARD_COAT.prompt),
        file = file_name(&neutral),
    ));

    // 2. Blender: per layout, the plate at three keys, then its light.
    for v in VIEWS {
        let [px, py, pw, ph] = v.plate();
        let unlit = scene(&v, Lit::Off, &neutral);
        let beauty = render(&unlit, &ctx.paths, &scratch.join(format!("{}_plate", v.name)))?;
        for (i, master) in beauty.iter().enumerate() {
            let name = format!("plate_{}_{i}.png", v.name);
            let mut im = img::load(master)?.to_channels(4);
            grade(&mut im);
            let small = img::box_down(&im, MASTER_SCALE);
            let b = brightness(&small, &v);
            println!(
                "  {name}: metal p95 {:.3}, max {:.3}; land p5 {:.3}, p50 {:.3}, p95 {:.3}; glass p99 {:.4}",
                b.p95, b.max, b.land[0], b.land[1], b.land[2], b.glass_p99
            );
            if b.p95 > LIMIT_P95 || b.max > LIMIT_MAX || b.glass_p99 > LIMIT_GLASS {
                return Err(tool_err(
                    "sim_input_trace",
                    format!("{name}: over the static limits (metal p95 {LIMIT_P95}, max {LIMIT_MAX}, glass p99 {LIMIT_GLASS}): {b:?}"),
                ));
            }
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let az = SWING.get(i).copied().unwrap_or(SWING[0]);
            rows.push(format!(
                "| `{name}` | the {view} instrument's unlit hardware, key at {az}° (sRGB, straight alpha) | {w}x{h} | {kb} KB | blender:hero (sim_input_trace::scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {px}..{x1}, y {py}..{y1}; hero rig with four surrounds at {STOPS} stops, graded to {EXPOSURE} with highlights eased from {KNEE} under {CEILING}, box-filtered to 1:1) seed=0; metal luminance p95 {p95:.3}, max {max:.3}, flat land p5 {land5:.3} to p95 {land95:.3}, glass p99 {glass:.4} | MIT (asset-forge) | drawn at full strength under everything live; the cluster cross-fades the three keys with the virtual light. Master `hero_{scene}/{file}` |",
                view = v.name,
                w = small.w,
                h = small.h,
                kb = bytes / 1024,
                x1 = px + pw,
                y1 = py + ph,
                p95 = b.p95,
                max = b.max,
                glass = b.glass_p99,
                land5 = b.land[0],
                land95 = b.land[2],
                scene = unlit.name,
                file = file_name(master),
            ));
            masters.push((master.clone(), format!("{} plate, key {az}°", v.name)));
        }

        let mut passes = Vec::with_capacity(2);
        for (tag, lit) in [("light_1", Lit::First), ("light_2", Lit::Second)] {
            let sc = scene(&v, lit, &neutral);
            let out = render(&sc, &ctx.paths, &scratch.join(format!("{}_{tag}", v.name)))?;
            let master = out
                .into_iter()
                .next()
                .ok_or_else(|| tool_err("sim_input_trace", "a light pass rendered nothing"))?;
            passes.push(img::box_down(&img::load(&master)?.to_channels(4), MASTER_SCALE));
            masters.push((master, format!("{} {tag}: one light group per colour channel", v.name)));
        }
        let [first, second] = passes.as_slice() else {
            return Err(tool_err("sim_input_trace", "two light passes expected"));
        };
        let cut = sprites(&v, first, second);
        let (im, spots) = atlas(&cut);
        let name = format!("light_{}.png", v.name);
        let bytes = img::save_png(&im, &out_dir.join(&name), false, true)?;
        rows.push(format!(
            "| `{name}` | the {view} instrument's light: neutral sprites of its lit caps on this hardware (sRGB, opaque, added) | {w}x{h} | {kb} KB | blender:hero (sim_input_trace::scene, the plate's scene with the studio off and one group glowing per colour channel, Cycles {SAMPLES} samples, box-filtered to 1:1; colour layer, then the white-hot core over it) seed=0 | MIT (asset-forge) | the cluster tints a sprite with the role's colour and adds it; see the table below |",
            view = v.name,
            w = im.w,
            h = im.h,
            kb = bytes / 1024,
        ));
        for (s, [x, y, w, h, core]) in cut.iter().zip(&spots) {
            atlas_rows.push(format!(
                "| `{name}` | `{}` | {}, {}, {}, {} | {x}, {y}, {w}, {h} | {core}, {y} | {} |",
                s.name, s.rect[0], s.rect[1], s.rect[2], s.rect[3], s.what
            ));
        }
    }

    // 3. Previews beside the masters.
    let previews = scratch.join("previews");
    std::fs::create_dir_all(&previews).map_err(|e| io_err(&previews, e))?;
    let written = write_previews(ctx.paths.masters.as_deref(), &masters, &previews)?;

    // 4. The cluster's own ledger.
    let mut md = String::from(
        "# SimInputTrace assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters sim_input_trace build --set sim_input_trace` (recipe `tools/asset-forge/src/recipes/sim_input_trace.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws procedural hardware and light when the files are missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## The light atlases\n\nPlace is `x0, y0, x1, y1` in local px round the layout's origin (4K px in the cockpit and on the hood); the lens sprite is lens 8's place and moves one pitch per lens.\n\n| File | Sprite | Place | Colour layer (x, y, w, h) | Core (x, y) | What |\n|---|---|---|---|---|---|\n");
    for r in &atlas_rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\sim_input_trace\\masters\\`)\n\nCopied by `--masters sim_input_trace`: the Blender outputs into `hero_sim_input_trace_<view>_<pass>\\`, the ComfyUI textures into `comfyui\\`.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let folder = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| s.to_string_lossy().to_string());
        let _ = writeln!(md, "| `{folder}/{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{written} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 1);
    Ok(())
}

/// Writes a `<folder>_<stem>_preview.png` (at most 1024 px wide, on black) of every master into
/// `dir`, and beside the masters when there is a masters folder. Returns how many were written.
fn write_previews(sink: Option<&Path>, masters: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    for (path, _) in masters {
        let src = img::load(path)?;
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
        let small = src.resize(
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
            false,
        );
        let flat = Img::from_fn(small.w, small.h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            let ch = |c: usize| small.get(x, y, c.min(small.c.max(1) - 1)) * a;
            [ch(0), ch(1), ch(2), 1.0]
        });
        let folder = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| s.to_string_lossy().to_string());
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let to = dir.join(format!("{folder}_{stem}_preview.png"));
        img::save_png(&flat, &to, false, true)?;
        if let Some(sink) = sink {
            copy_master(sink, "previews", &to)?;
        }
    }
    Ok(masters.len())
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

/// A prompt on one line.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_to_a_rounded_rectangle_is_positive_inside() {
        let r = [0.0, 0.0, 40.0, 20.0];
        assert!((inside(r, [5.0; 4], 20.0, 10.0) - 10.0).abs() < 1e-4);
        assert!(inside(r, [5.0; 4], 20.0, 0.0).abs() < 1e-4);
        assert!((inside(r, [5.0; 4], 20.0, -3.0) + 3.0).abs() < 1e-4);
        // The corner is cut round: the square's own corner lies outside by (√2 − 1) · 5.
        assert!((inside(r, [5.0; 4], 0.0, 0.0) + 5.0 * (2f32.sqrt() - 1.0)).abs() < 1e-3);
        // Each corner takes its own radius.
        assert!(inside(r, [5.0, 0.0, 5.0, 5.0], 40.0, 0.0).abs() < 1e-4);
    }

    #[test]
    fn the_lens_row_sits_where_the_board_draws_it() {
        // Board r5: lens 1 at x 172 and lens 16 at x 607 (cockpit), 398 and 765.5 (hood); the row is
        // centred in the channel, 36 and 20 px under the anchor's own zero.
        let (a, b) = (COCKPIT.lens_rect(0), COCKPIT.lens_rect(15));
        assert_eq!([a[0], a[1], a[2], a[3]], [172.0, -172.0, 194.0, -150.0]);
        assert_eq!(b[0], 607.0);
        let (a, b) = (HOOD.lens_rect(0), HOOD.lens_rect(15));
        assert_eq!([a[0], a[1], a[2], a[3]], [398.0, -144.0, 416.5, -124.0]);
        assert_eq!(b[0], 765.5);
        assert_eq!(COCKPIT.channel(), [-708.0, -176.0, 696.0, -146.0]);
        assert_eq!(COCKPIT.fin_rect(), [691.5, -180.0, 694.5, -142.0]);
        // The compact board counts from the box's centre.
        let (a, b) = (COMPACT.lens_rect(0), COMPACT.lens_rect(15));
        assert_eq!([a[0], a[1], a[2], a[3]], [-126.0, -241.0, -96.0, -211.0]);
        assert_eq!(b[0], 444.0);
        assert_eq!(COMPACT.channel(), [-570.0, -246.0, 558.0, -206.0]);
        assert_eq!(COMPACT.red_rect(), [488.0, -237.0, 548.0, -215.0]);
        assert_eq!(COMPACT.fin_rect(), [553.0, -251.0, 558.0, -201.0]);
    }

    #[test]
    fn a_ring_keeps_its_point_count_past_the_corner_radius() {
        let r = [0.0, 0.0, 30.0, 20.0];
        let n = ring(r, 4.0, 0.0).len();
        for d in [0.0, 2.0, 4.0, 7.0, 50.0] {
            let points = ring(r, 4.0, d);
            assert_eq!(points.len(), n);
            assert!(points.iter().flatten().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn the_frame_has_real_openings() {
        // No vertex of the sculpted frame lies in the channel or the face opening.
        let v = COCKPIT;
        let Body::Housing(r) = v.body else {
            panic!("the cockpit has a housing");
        };
        let s = scene(&v, Lit::Off, Path::new("macro.png"));
        let frame = s.parts.iter().find(|p| p.name == "frame");
        let Some(crate::hero::part::Shape::Mesh(mesh)) = frame.map(|p| &p.shape) else {
            panic!("the frame is a mesh");
        };
        assert!(!mesh.verts.is_empty());
        for p in &mesh.verts {
            assert!(inside(v.channel(), [v.detail.chan_r; 4], p[0], p[1]) < 0.05, "{p:?}");
            assert!(inside(v.strip(), [16.0, 16.0, 3.0, 3.0], p[0], p[1]) < 0.05, "{p:?}");
            assert!(inside(v.opening(), [3.0, 3.0, 16.0, 16.0], p[0], p[1]) < 0.05, "{p:?}");
            assert!(inside(v.rect(v.house), [r; 4], p[0], p[1]) > -0.05, "{p:?}");
        }
        assert_eq!(mesh.faces.len(), mesh.mats.len());
    }

    #[test]
    fn every_layout_has_its_parts_and_lights_one_group_per_channel() {
        let count = |s: &Scene, name: &str| s.parts.iter().filter(|p| p.name.starts_with(name)).count();
        for v in VIEWS {
            let s = scene(&v, Lit::Off, Path::new("macro.png"));
            assert_eq!(count(&s, "lens_"), LENSES, "{}", v.name);
            assert_eq!(count(&s, "collar_"), LENSES, "{}", v.name);
            assert_eq!(
                count(&s, "frame") + count(&s, "carrier"),
                1,
                "{}: one body round the channel",
                v.name
            );
            assert_eq!(count(&s, "pedal_bar_"), if v.bars.is_some() { 2 } else { 0 });
            assert_eq!(count(&s, "divider"), usize::from(v.div.is_some()));
            // The key comes first: the swing turns every light by the key's own turn.
            assert_eq!(s.rig.lights.first().map(|l| l.name), Some("key"));
            for lit in [Lit::First, Lit::Second] {
                let s = scene(&v, lit, Path::new("macro.png"));
                assert!(s.rig.lights.is_empty() && s.rig.hdri == 0.0 && !s.passes.swing);
            }
        }
    }

    #[test]
    fn the_land_measure_reads_the_metal_beside_the_channel_and_nothing_else() {
        for v in VIEWS {
            let [px, py, pw, ph] = v.plate();
            let rail = v.rect([v.house[0], v.rail[0], v.house[2], v.rail[1]]);
            let (mut n, mut above, mut below) = (0, 0, 0);
            for j in 0..ph as usize {
                for i in 0..pw as usize {
                    let (x, y) = (px + i as f32 + 0.5, py + j as f32 + 0.5);
                    if !on_land(&v, x, y) {
                        continue;
                    }
                    n += 1;
                    above += usize::from(y < v.mid());
                    below += usize::from(y > v.mid());
                    assert!(y > rail[1] && y < rail[3], "{}: {x}, {y}", v.name);
                    assert!(
                        inside(v.channel(), [v.detail.chan_r; 4], x, y) < 0.0,
                        "{}: {x}, {y}",
                        v.name
                    );
                }
            }
            assert!(
                n > 1500 && above > 700 && below > 700,
                "{}: {n} ({above}, {below})",
                v.name
            );
        }
    }

    #[test]
    fn the_grade_keeps_darks_and_eases_highlights_under_the_ceiling() {
        assert_eq!(ease_highlight(0.05), 0.05);
        let mut last = 0.0;
        for i in 0..200 {
            let y = ease_highlight(i as f32 * 0.05);
            assert!(y >= last && y < CEILING + 1e-6);
            last = y;
        }
    }

    #[test]
    fn the_hero_script_takes_the_materials() {
        let s = script().unwrap_or_default();
        assert!(s.contains("BUILDERS['sit_hardcoat']"));
        let (ours, build) = (s.find("def mat_sit_light"), s.find(HERO_ANCHOR));
        assert!(ours.is_some() && ours < build);
    }

    #[test]
    fn every_sprite_lies_on_the_plate_and_in_the_atlas() {
        for v in VIEWS {
            let [px, py, pw, ph] = v.plate();
            let pass = Img::new(pw as usize, ph as usize, 4);
            let cut = sprites(&v, &pass, &pass);
            assert_eq!(cut.len(), if v.bars.is_some() { 5 } else { 4 });
            for s in &cut {
                assert!(s.rect[0] >= px && s.rect[1] >= py, "{} {}", v.name, s.name);
                assert!(s.rect[2] <= px + pw && s.rect[3] <= py + ph, "{} {}", v.name, s.name);
            }
            let (im, spots) = atlas(&cut);
            for [x, y, w, h, core] in spots {
                assert!(x + w < core && core + w < im.w && y + h < im.h);
            }
        }
    }
}
