//! The guard stones along the road: eight blocks of split-stone masonry, eight and a half metres
//! long, with two iron bars across every gap, as in the benchmark photo.
//!
//! `masonry` builds the walls, this module lays them round a block, and Blender renders the
//! blocks in the light of a car that drives past: the dash cannot work out their relief and
//! their shadows live. The colour of the light stays with the dash.
use crate::img::Img;
use serde_json::{json, Value};
use std::f32::consts::{FRAC_PI_2, PI};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Metres from one stone to the next, and the gap between them.
pub const PITCH: f32 = 10.0;
/// The gap between two stones.
pub const GAP: f32 = 1.5;
/// Height and thickness of a stone, metres.
pub const HIGH: f32 = 0.95;
/// Thickness of a stone.
pub const THICK: f32 = 0.614;
/// Metres the top adds to the wall that the dash draws, as the lens sees it from above.
pub const LIT: f32 = 0.14;
/// How round the edges are.
const ARRIS: f32 = 0.07;
/// The outline runs through the stones that stand so high over the mortar's bed; the highest
/// ones stand out a little.
const PROUD: f32 = 0.08;
/// Texel densities of the cells, a metre along, and the rows from the foot to the far edge.
pub const DENSITY: [f32; 4] = [24.0, 12.0, 6.0, 3.0];
/// Rows of each cell.
pub const ROWS: [usize; 4] = [32, 16, 8, 4];
/// One picture: its size and the metres it shows. Four of them make the 80 metres.
pub const PICTURE: [usize; 2] = [4096, 224];
/// Metres along the road one picture shows.
pub const SHOWS: f32 = 20.0;
/// Pictures of each view.
pub const STRIPS: usize = 4;
/// The camera looks down so many degrees, about as the dash's lens does.
const DOWN: f32 = 17.4;
/// Rows from the foot to the edge between the face and the top.
const EDGE_ROW: usize = 186;
/// The two iron bars across a gap: heights and radius, metres.
pub const BARS: [f32; 2] = [0.35, 0.70];
const BAR: f32 = 0.025;
/// The light a stone returns on its face and on its top, on average, seen from the road and from
/// behind. The lamps are lower than the wall, so its top stays darker than its face (in the
/// benchmark photo a third of it), and its back gets next to nothing.
pub const LEVELS: [(&str, [f32; 2]); 2] = [("in", [0.43, 0.15]), ("out", [0.015, 0.30])];
/// The lamps' light at the foot of a face and under its top: their beam ends at their own height.
const BEAM: [f32; 2] = [1.2, 0.8];
/// The colour of what the road and the slope throw back at the dark side: red, green, blue.
const BOUNCE: [f32; 3] = [1.0, 0.72, 0.45];

/// The exposure the pressed picture of the lit stones is made for.
const STRONG: f32 = 2.2;

/// Metres of masonry from foot to foot over a stone.
pub fn over() -> f32 {
    2.0 * (HIGH - ARRIS) + THICK - 2.0 * ARRIS + PI * ARRIS
}

/// Metres of masonry along a stone.
pub fn long() -> f32 {
    PITCH - GAP
}

/// The outline of a stone from the road's foot over the top to the other foot: the place and
/// the way out of the stone, each as (across, up).
fn outline(s: f32) -> ([f32; 2], [f32; 2]) {
    let (side, top, arc) = (HIGH - ARRIS, THICK - 2.0 * ARRIS, FRAC_PI_2 * ARRIS);
    let turn = |a: f32, c: [f32; 2]| {
        let out = [-a.cos(), a.sin()];
        ([c[0] + ARRIS * out[0], c[1] + ARRIS * out[1]], out)
    };
    let mut s = s;
    if s < side {
        return ([0.0, s], [-1.0, 0.0]);
    }
    s -= side;
    if s < arc {
        return turn(s / ARRIS, [ARRIS, side]);
    }
    s -= arc;
    if s < top {
        return ([ARRIS + s, HIGH], [0.0, 1.0]);
    }
    s -= top;
    if s < arc {
        return turn(FRAC_PI_2 + s / ARRIS, [THICK - ARRIS, side]);
    }
    ([THICK, (side - s + arc).max(0.0)], [1.0, 0.0])
}

/// The surface of one stone as a grid of vertices: along, across, up and brightness.
#[derive(Debug, Clone)]
pub struct Block {
    /// Four numbers for each vertex, row by row.
    data: Vec<f32>,
}

impl Block {
    /// Vertices along and over a stone, about `step` metres apart.
    pub fn grid(step: f32) -> [usize; 2] {
        [long(), over()].map(|m| (m / step).round() as usize + 1)
    }

    /// Lays a wall of masonry round a stone: how far each vertex stands over the mortar's bed (m)
    /// and how bright it is (mean 1), as pictures with one texel for every vertex of the grid.
    pub fn new(heights: &Img, greys: &Img, step: f32) -> Self {
        let grid = Self::grid(step);
        let mut data = Vec::with_capacity(4 * grid[0] * grid[1]);
        for j in 0..grid[1] {
            let (at, out) = outline(over() * j as f32 / (grid[1] - 1) as f32);
            for i in 0..grid[0] {
                let u = long() * (i as f32 / (grid[0] - 1) as f32 - 0.5);
                // The ends run back in a quarter circle too.
                let left = (ARRIS - (long() / 2.0 - u.abs())).max(0.0);
                let back = ARRIS - (ARRIS * ARRIS - left * left).max(0.0).sqrt();
                // A joint ends before it passes the middle of a round edge.
                let d = (heights.get(i, j, 0) - PROUD).max(-0.9 * ARRIS) - back;
                data.extend([u, at[0] + out[0] * d, at[1] + out[1] * d, greys.get(i, j, 0)]);
            }
        }
        Self { data }
    }

    /// The vertices as Blender reads them.
    pub fn bytes(&self) -> Vec<u8> {
        self.data.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
}

/// Where the camera stands: on the road, or behind the stones.
#[derive(Debug, Clone, Copy)]
pub struct View {
    /// Behind the stones.
    pub behind: bool,
}

impl View {
    /// Where the camera looks and which way is up in its picture, as (across, up).
    fn axes(self) -> ([f32; 2], [f32; 2]) {
        let (sin, cos) = DOWN.to_radians().sin_cos();
        let way = if self.behind { -1.0 } else { 1.0 };
        ([way * cos, -sin], [way * sin, cos])
    }

    /// The foot this camera sees.
    fn foot(self) -> f32 {
        if self.behind {
            THICK
        } else {
            0.0
        }
    }

    /// The row of a place, counted up from the foot.
    #[cfg(test)]
    fn row(self, across: f32, up: f32) -> f32 {
        let (_, v) = self.axes();
        ((across - self.foot()) * v[0] + up * v[1]) * PICTURE[0] as f32 / SHOWS
    }

    fn request(self) -> Value {
        let (look, up) = self.axes();
        let half = PICTURE[1] as f32 / PICTURE[0] as f32 * SHOWS / 2.0;
        json!({
            "look": [0.0, look[0], look[1]],
            "middle": [0.0, self.foot() + up[0] * half, up[1] * half],
        })
    }
}

/// What Blender is asked for. The stones' files hold [`Block::bytes`].
pub fn request(out: &Path, stones: &[PathBuf], grid: [usize; 2], samples: u32) -> Value {
    // The lamps throw their light almost along the wall, level; the sky is the light that the
    // road and the slope throw back; `skim` comes over the stones from the road.
    json!({
        "out": out,
        "stones": stones,
        "grid": grid,
        "samples": samples,
        "picture": PICTURE,
        "wide": SHOWS,
        "strips": STRIPS,
        "pitch": PITCH,
        "bars": { "up": BARS, "across": THICK / 2.0, "radius": BAR, "long": GAP + 0.5 },
        "views": {
            "in": View { behind: false }.request(),
            "out": View { behind: true }.request(),
        },
        "suns": {
            "key": { "way": [0.95, 0.31, -0.02], "wide": 16.0 },
            "skim": { "way": [0.62, 0.70, -0.36], "wide": 12.0 },
        },
        "shots": [["in", "key"], ["in", "sky"], ["out", "sky"], ["out", "skim"]],
    })
}

/// The file of one shot.
pub fn shot(out: &Path, view: &str, light: &str, strip: usize) -> PathBuf {
    out.join(format!("{view}_{light}_{strip}.exr"))
}

/// The light over these rows (counted up from the foot) for each covered texel.
fn mean(img: &Img, rows: Range<usize>) -> f32 {
    let (mut light, mut cover) = (0.0f64, 0.0f64);
    for up in rows {
        for x in 0..img.w {
            light += f64::from(img.get(x, img.h - 1 - up, 0));
            cover += f64::from(img.get(x, img.h - 1 - up, 3));
        }
    }
    (light / cover.max(1e-6)) as f32
}

/// The lamps' light on the stones' faces, which gets weaker upwards (see [`BEAM`]).
pub fn beam(sheet: &Img) -> Img {
    Img::from_fn(sheet.w, sheet.h, 4, |x, y| {
        let up = ((sheet.h - 1 - y) as f32 / EDGE_ROW as f32).min(1.0);
        let share = BEAM[0] + (BEAM[1] - BEAM[0]) * up;
        [0, 1, 2, 3].map(|ch| sheet.get(x, y, ch) * if ch < 3 { share } else { 1.0 })
    })
}

/// Mixes two lightings of one view (linear, premultiplied) so that the face and the top return
/// `want` on average. Bright grains end softly under 1, as on film.
pub fn grade(face: &Img, top: &Img, want: [f32; 2]) -> Img {
    let rows = [0..EDGE_ROW, EDGE_ROW..face.h];
    let m = rows.clone().map(|r| [mean(face, r.clone()), mean(top, r)]);
    let mix = |gain: [f32; 2]| {
        Img::from_fn(face.w, face.h, 4, |x, y| {
            let a = face.get(x, y, 3).clamp(0.0, 1.0);
            let light = gain[0] * face.get(x, y, 0) + gain[1] * top.get(x, y, 0);
            let v = if a > 1e-4 { a * (1.0 - (-light / a).exp()) } else { 0.0 };
            [v, v, v, a]
        })
    };
    // The soft end takes light away, so the aim is corrected until the means are right.
    let (mut aim, mut out) = (want, face.clone());
    for _ in 0..12 {
        let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let gain = if det.abs() > 1e-9 {
            [
                ((aim[0] * m[1][1] - aim[1] * m[0][1]) / det).max(0.0),
                ((aim[1] * m[0][0] - aim[0] * m[1][0]) / det).max(0.0),
            ]
        } else {
            [aim[0] / m[0][0].max(1e-6), 0.0]
        };
        out = mix(gain);
        for (k, r) in rows.iter().enumerate() {
            aim[k] *= (want[k] / mean(&out, r.clone()).max(1e-6)).clamp(0.5, 2.0);
        }
    }
    out
}

/// The lit stones where the light is strong, outside a bend and beside the car: the film presses
/// their grain together. `level` is the mean of the faces in `sheet`, the picture for weak light.
pub fn pressed(sheet: &Img, level: f32) -> Img {
    let film = |v: f32| 1.0 - (-(v * STRONG).powf(1.3)).exp();
    Img::from_fn(sheet.w, sheet.h, 4, |x, y| {
        let a = sheet.get(x, y, 3);
        let v = if a > 1e-4 { sheet.get(x, y, 0) / a / level } else { 0.0 };
        let v = (level * film(v) / film(1.0)).min(1.0) * a;
        [v, v, v, a]
    })
}

/// The side that the lamps never see: warm light on the faces, neutral light on the tops.
pub fn bounced(sheet: &Img) -> Img {
    Img::from_fn(sheet.w, sheet.h, 4, |x, y| {
        let up = sheet.h - 1 - y;
        [0, 1, 2, 3].map(|ch| {
            let colour = BOUNCE.get(ch).filter(|_| up < EDGE_ROW);
            sheet.get(x, y, ch) * colour.unwrap_or(&1.0)
        })
    })
}

/// The strips of one view side by side: the whole 80 metres, the road's way from left to right.
pub fn join(strips: &[Img], view: View) -> Img {
    let w = strips[0].w;
    Img::from_fn(w * strips.len(), strips[0].h, 4, |x, y| {
        // The camera behind the stones sees them mirrored.
        let at = if view.behind { w - 1 - x % w } else { x % w };
        [0, 1, 2, 3].map(|ch| strips[x / w].get(at, y, ch))
    })
}

/// Shrinks a picture to any size; every texel counts with the share of it that is covered.
fn area(src: &Img, w: usize, h: usize) -> Img {
    let shares = |from: usize, to: usize| -> Vec<Vec<(usize, f32)>> {
        let k = from as f32 / to as f32;
        (0..to)
            .map(|i| {
                let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
                (a as usize..(b.ceil() as usize).min(from))
                    .map(|q| (q, ((q + 1) as f32).min(b) - (q as f32).max(a)))
                    .map(|(q, s)| (q, s.max(0.0) / k))
                    .collect()
            })
            .collect()
    };
    let (xs, ys) = (shares(src.w, w), shares(src.h, h));
    let mut rows = Img::new(w, src.h, 4);
    for y in 0..src.h {
        for (x, share) in xs.iter().enumerate() {
            for ch in 0..4 {
                rows.set(x, y, ch, share.iter().map(|(q, s)| s * src.get(*q, y, ch)).sum());
            }
        }
    }
    let mut out = Img::new(w, h, 4);
    for (y, share) in ys.iter().enumerate() {
        for x in 0..w {
            for ch in 0..4 {
                out.set(x, y, ch, share.iter().map(|(q, s)| s * rows.get(x, *q, ch)).sum());
            }
        }
    }
    out
}

/// A cell of the dash's texture, its first row at the foot.
pub fn cell(sheet: &Img, level: usize) -> Img {
    let small = area(
        sheet,
        (STRIPS as f32 * SHOWS * DENSITY[level]).round() as usize,
        ROWS[level],
    );
    Img::from_fn(small.w, small.h, 4, |x, y| {
        [0, 1, 2, 3].map(|ch| small.get(x, small.h - 1 - y, ch))
    })
}

/// Blender's part: it only sets up what [`request`] says.
pub const BODY: &str = r#"
import numpy as np

sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=4)
view(sc, 'Standard')
resolution(sc, ARGS['picture'][0], ARGS['picture'][1])
sc.render.filter_size = 1.0

def surface(name, rough, grey=None):
    m, nt = new_mat(name)
    p = node(nt, 'ShaderNodeBsdfPrincipled')
    p.inputs['Roughness'].default_value = rough
    if grey is None:
        at = node(nt, 'ShaderNodeAttribute', attribute_name='grey')
        lk(nt, math_node(nt, 'MULTIPLY', at.outputs['Fac'], vb=0.38), p.inputs['Base Color'])
    else:
        p.inputs['Base Color'].default_value = (grey, grey, grey, 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, p.outputs[0], out.inputs['Surface'])
    return m

MASONRY = surface('masonry', 0.9)
IRON = surface('iron', 0.5, 0.16)
COLS, ROWS = ARGS['grid']

def stone(path):
    d = np.fromfile(path, '<f4').reshape(ROWS * COLS, 4)
    me = bpy.data.meshes.new('stone')
    me.vertices.add(ROWS * COLS)
    me.vertices.foreach_set('co', d[:, :3].ravel())
    i = np.arange((ROWS - 1) * COLS, dtype=np.int32).reshape(ROWS - 1, COLS)[:, :-1].ravel()
    corners = np.stack([i, i + 1, i + 1 + COLS, i + COLS], 1).astype(np.int32)
    me.loops.add(corners.size)
    me.loops.foreach_set('vertex_index', corners.ravel())
    me.polygons.add(len(i))
    me.polygons.foreach_set('loop_start', np.arange(0, corners.size, 4, dtype=np.int32))
    me.polygons.foreach_set('use_smooth', np.ones(len(i), dtype=bool))
    at = me.attributes.new('grey', 'FLOAT', 'POINT')
    at.data.foreach_set('value', d[:, 3].copy())
    me.update(calc_edges=True)
    me.validate()
    me.materials.append(MASONRY)
    return me

MESHES = [stone(p) for p in ARGS['stones']]
log('stones', len(MESHES), 'of', COLS * ROWS, 'vertices')

bars = ARGS['bars']
for x in (-ARGS['pitch'], 0.0, ARGS['pitch']):
    for up in bars['up']:
        bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=bars['radius'], depth=bars['long'],
            location=(x, bars['across'], up), rotation=(0.0, math.pi / 2, 0.0))
        bar = bpy.context.object
        bar.data.materials.append(IRON)
        for f in bar.data.polygons:
            f.use_smooth = True

SUNS = {}
for name, s in ARGS['suns'].items():
    l = bpy.data.lights.new(name, 'SUN')
    l.energy = 3.0
    l.angle = math.radians(s['wide'])
    o = bpy.data.objects.new(name, l)
    o.rotation_euler = Vector(s['way']).to_track_quat('-Z', 'Y').to_euler()
    SUNS[name] = link(o)

w = bpy.data.worlds.new('sky')
sc.world = w
try:
    w.use_nodes = True
except Exception:
    pass
w.node_tree.nodes.clear()
sky = node(w.node_tree, 'ShaderNodeBackground')
sky.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
lk(w.node_tree, sky.outputs[0], node(w.node_tree, 'ShaderNodeOutputWorld').inputs['Surface'])

CAMS = {}
for name, v in ARGS['views'].items():
    cam = ortho_cam(sc, ARGS['wide'])
    look = Vector(v['look'])
    cam.location = Vector(v['middle']) - 20.0 * look
    cam.rotation_euler = look.to_track_quat('-Z', 'Y').to_euler()
    CAMS[name] = cam

n = len(MESHES)
for strip in range(ARGS['strips']):
    # The two stones in the picture, and the ones beside it for their shadows.
    row = []
    for k in range(-1, 3):
        ob = bpy.data.objects.new('stone', MESHES[(2 * strip + k) % n])
        ob.location = (ARGS['pitch'] * (k - 0.5), 0.0, 0.0)
        row.append(link(ob))
    for name, light in ARGS['shots']:
        for s, o in SUNS.items():
            o.hide_render = s != light
        sky.inputs['Strength'].default_value = 1.0 if light == 'sky' else 0.0
        sc.camera = CAMS[name]
        save(sc, os.path.join(OUT, f'{name}_{light}_{strip}.exr'), exr=True)
    for ob in row:
        bpy.data.objects.remove(ob)

done()
"#;

#[cfg(test)]
mod tests {
    use super::super::masonry::DEEP;
    use super::*;

    /// A stone that stands `high` metres over the mortar's bed all round: its vertices along and
    /// over, and each one's place (along, across from the road's side, up).
    fn level(high: f32, step: f32) -> ([usize; 2], Vec<[f32; 3]>) {
        let grid = Block::grid(step);
        let even = |v: f32| Img::from_fn(grid[0], grid[1], 1, |_, _| [v, 0.0, 0.0, 1.0]);
        let block = Block::new(&even(high), &even(1.0), step);
        let places = block.data.chunks(4).map(|v| [v[0], v[1], v[2]]).collect();
        (grid, places)
    }

    #[test]
    fn a_stone_measures_what_the_dash_draws() {
        let (grid, p) = level(PROUD, 0.02);
        assert_eq!(p.len(), grid[0] * grid[1]);
        let range = |k: usize| {
            p.iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v[k]), hi.max(v[k])))
        };
        let near = |(lo, hi): (f32, f32), a: f32, b: f32| (lo - a).abs() < 1e-3 && (hi - b).abs() < 1e-3;
        assert!(near(range(0), -4.25, 4.25), "{:?}", range(0));
        assert!(near(range(1), 0.0, THICK), "{:?}", range(1));
        assert!(near(range(2), 0.0, HIGH), "{:?}", range(2));
    }

    #[test]
    fn stones_and_mortar_lie_as_deep_as_the_masonry_says() {
        // In the middle of the road's face and of the top.
        let at = |high: f32, share: f32| {
            let ([along, over], p) = level(high, 0.02);
            p[(over as f32 * share) as usize * along + along / 2]
        };
        for high in [0.03, 0.06, DEEP] {
            let out = high - PROUD;
            assert!((at(PROUD, 0.2)[1] - at(high, 0.2)[1] - out).abs() < 1e-4, "{high}");
            assert!((at(high, 0.5)[2] - at(PROUD, 0.5)[2] - out).abs() < 1e-4, "{high}");
        }
    }

    #[test]
    fn the_deepest_joint_does_not_fold_the_round_edges() {
        let ([along, rows], p) = level(0.0, 0.01);
        for j in 0..rows - 1 {
            let (_, out) = outline(over() * (j as f32 + 0.5) / (rows - 1) as f32);
            let [a, c] = [j, j + 1].map(|j| p[j * along + along / 2]);
            let on = (c[1] - a[1]) * out[1] - (c[2] - a[2]) * out[0];
            assert!(on > 0.0, "row {j} runs back by {on}");
        }
    }

    #[test]
    fn the_highest_stones_still_fit_into_the_picture() {
        let (_, places) = level(DEEP, 0.02);
        for behind in [false, true] {
            for p in &places {
                let row = View { behind }.row(p[1], p[2]);
                assert!(row < PICTURE[1] as f32, "{p:?} lies in row {row}");
            }
        }
    }

    #[test]
    fn every_edge_is_round() {
        let ([along, rows], p) = level(PROUD, 0.01);
        // The road's face runs back at both ends.
        let row = &p[along * (rows / 6)..][..along];
        assert!((row[0][1] - ARRIS).abs() < 1e-3 && (row[along - 1][1] - ARRIS).abs() < 1e-3);
        assert!(row[along / 2][1].abs() < 1e-4);
        // The top edge follows a quarter circle.
        let corner = p
            .iter()
            .filter(|v| v[0].abs() < 1.0 && v[1] < ARRIS - 1e-3 && v[2] > HIGH - ARRIS + 1e-3);
        for v in corner {
            let r = (v[1] - ARRIS).hypot(v[2] - (HIGH - ARRIS));
            assert!((r - ARRIS).abs() < 1e-3, "{v:?}");
        }
    }

    #[test]
    fn the_script_says_when_it_is_done() {
        assert!(BODY.ends_with("\ndone()\n"));
    }

    #[test]
    fn a_picture_just_holds_the_stone() {
        for behind in [false, true] {
            let near = if behind { THICK } else { 0.0 };
            assert!(View { behind }.row(near, 0.0).abs() < 1e-3);
            let top = View { behind }.row(THICK - near, HIGH);
            assert!((222.0..224.0).contains(&top), "{top}");
            // The edge between the face and the top.
            assert!((View { behind }.row(near, HIGH) - EDGE_ROW as f32).abs() < 1.0);
        }
    }

    /// Two lightings of a wall: one on the face, one from above, with some texture.
    fn lit(face: f32, top: f32) -> Img {
        Img::from_fn(400, PICTURE[1], 4, |x, y| {
            let up = PICTURE[1] - 1 - y;
            let a = if x % 200 < 170 { 1.0 } else { 0.0 };
            let v = if up < EDGE_ROW { face } else { top } * (0.5 + (x % 7) as f32 / 6.0);
            [v * a, v * a, v * a, a]
        })
    }

    #[test]
    fn the_face_and_the_top_get_the_light_they_should() {
        // From the road: the lamps, then the sky. From behind: the sky, then what skims the top.
        let light = [[lit(0.8, 0.02), lit(0.3, 0.6)], [lit(0.3, 0.6), lit(0.0, 0.7)]];
        for ([a, b], (_, want)) in light.iter().zip(LEVELS) {
            let g = grade(a, b, want);
            let (f, t) = (mean(&g, 0..EDGE_ROW), mean(&g, EDGE_ROW..PICTURE[1]));
            assert!(
                (f - want[0]).abs() < 0.01 && (t - want[1]).abs() < 0.01,
                "{f} {t} for {want:?}"
            );
            assert!(g.data.iter().all(|v| (0.0..=1.0).contains(v)));
            assert_eq!(g.get(190, 100, 3), 0.0);
        }
    }

    /// The benchmark photo, four stones, linear: the top returns 0.67, 0.22, 0.43 and 0.14 of the
    /// face's light.
    #[test]
    fn the_top_is_darker_than_the_lit_face_as_in_the_photo() {
        let (_, [face, top]) = LEVELS[0];
        assert!((0.14..0.67).contains(&(top / face)), "{}", top / face);
    }

    /// In the same photo the face's upper third returns 0.90, 0.62, 0.94 and 0.21 of what its
    /// lower third does; the median is 0.76.
    #[test]
    fn a_lit_face_gets_darker_upwards_as_in_the_photo() {
        let even = Img::from_fn(8, PICTURE[1], 4, |x, _| if x < 4 { [0.5; 4] } else { [0.0; 4] });
        let lit = beam(&even);
        let third = |k: usize| mean(&lit, k * EDGE_ROW / 3..(k + 1) * EDGE_ROW / 3);
        assert!((third(2) / third(0) - 0.76).abs() < 0.03, "{} {}", third(2), third(0));
        assert!((mean(&lit, 0..EDGE_ROW) - 1.0).abs() < 0.01, "the mean stays");
        assert!((0..even.w * even.h).all(|k| lit.data[k * 4 + 3] == even.data[k * 4 + 3]));
    }

    #[test]
    fn the_dark_side_is_warm_and_its_top_neutral() {
        let s = bounced(&Img::from_fn(2, PICTURE[1], 4, |_, _| [0.4, 0.4, 0.4, 0.8]));
        let at = |up: usize| [0, 1, 2, 3].map(|ch| s.get(0, PICTURE[1] - 1 - up, ch));
        for (got, want) in [
            (at(20), [0.4, 0.288, 0.18, 0.8]),
            (at(EDGE_ROW + 10), [0.4, 0.4, 0.4, 0.8]),
        ] {
            assert!(
                got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5),
                "{got:?} for {want:?}"
            );
        }
    }

    #[test]
    fn strong_light_presses_the_grain_of_the_stones_together() {
        let (level, want) = (LEVELS[0].1[0], [0.4_f32, 0.7, 1.0, 1.5]);
        let sheet = Img::from_fn(5, 1, 4, |x, _| {
            // Half covered, so that the cover has to be kept out of the film.
            let v = want.get(x).map_or(0.0, |k| k * level * 0.5);
            [v, v, v, if x < 4 { 0.5 } else { 0.0 }]
        });
        let p = pressed(&sheet, level);
        let at = |x: usize| p.get(x, 0, 0) / 0.5 / level;
        assert!((at(2) - 1.0).abs() < 1e-5, "a middling grain stays: {}", at(2));
        assert!(
            (at(0) - 0.6088).abs() < 1e-3 && (at(1) - 0.8810).abs() < 1e-3,
            "{} {}",
            at(0),
            at(1)
        );
        assert!(at(3) > 1.0 && at(3) < 1.07, "the brightest hardly stand out: {}", at(3));
        assert!((0..4).all(|x| p.get(x, 0, 3) == 0.5 && p.get(x, 0, 1) == p.get(x, 0, 0)));
        assert_eq!([0, 1, 2, 3].map(|ch| p.get(4, 0, ch)), [0.0; 4]);
    }

    #[test]
    fn a_cell_starts_at_the_foot_and_keeps_the_gaps_in_place() {
        // Bright at the foot, open for a metre and a half round every tenth metre.
        let rows: Vec<Img> = (0..4)
            .map(|r| {
                Img::from_fn(PICTURE[0], PICTURE[1], 4, |x, y| {
                    let u = (x as f32 + 0.5) / PICTURE[0] as f32 * SHOWS + r as f32 * SHOWS;
                    let a = if (u % PITCH - PITCH / 2.0).abs() < (PITCH - GAP) / 2.0 {
                        1.0
                    } else {
                        0.0
                    };
                    let v = if y > PICTURE[1] / 2 { 0.8 } else { 0.2 };
                    [v * a, v * a, v * a, a]
                })
            })
            .collect();
        let sheet = join(&rows, View { behind: false });
        for (level, density) in DENSITY.iter().enumerate() {
            let c = cell(&sheet, level);
            assert_eq!((c.w, c.h), ((80.0 * density) as usize, ROWS[level]));
            let at = |u: f32| (u * density) as usize;
            assert!(c.get(at(5.0), 0, 0) > 0.75 && c.get(at(45.0), c.h - 1, 0) < 0.25);
            assert!(c.get(at(10.0), 1, 3) < 0.01 && c.get(at(8.5), 1, 3) > 0.99 && c.get(at(71.2), 1, 3) > 0.99);
        }
    }

    #[test]
    fn shrinking_by_an_odd_factor_loses_no_light() {
        let src = Img::from_fn(1000, 30, 4, |x, y| {
            [((x * 7 + y * 3) % 11) as f32 / 10.0, 0.0, 0.0, 1.0]
        });
        let small = area(&src, 117, 7);
        let sum = |i: &Img| (0..i.w * i.h).map(|k| i.data[k * 4]).sum::<f32>() / (i.w * i.h) as f32;
        assert!((sum(&small) - sum(&src)).abs() < 1e-4, "{} {}", sum(&small), sum(&src));
        assert!((0..117 * 7).all(|k| (small.data[k * 4 + 3] - 1.0).abs() < 1e-5));
    }

    #[test]
    fn a_stone_stands_at_the_same_metre_from_both_sides() {
        let strip = |a: f32| Img::from_fn(2, 1, 4, |x, _| [a + x as f32; 4]);
        let row = |view| {
            let sheet = join(&[strip(1.0), strip(3.0)], view);
            (0..4).map(|x| sheet.get(x, 0, 0)).collect::<Vec<_>>()
        };
        assert_eq!(row(View { behind: false }), [1.0, 2.0, 3.0, 4.0]);
        // The camera behind the stones has the road's far end on its left.
        assert_eq!(row(View { behind: true }), [2.0, 1.0, 4.0, 3.0]);
    }
}
