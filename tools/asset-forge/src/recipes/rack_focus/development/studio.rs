//! The light. Polished obsidian shows nothing but its surroundings, so the studio is one dome of
//! graded soft boxes, painted for the reflections it leaves: a crescent on the face under the
//! barrel that fades out before the numerals, and a shape in every polished edge that ends on the
//! part. The dome is a mesh whose cells glow in fixed steps.
use super::stone::{crown, ease, FALL_R, LEVEL_Y, RAIL_Y};
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;

/// The dome's radius: far outside the camera, so the light falls alike on the whole plate.
const RADIUS: f64 = 9000.0;
/// What the picture gets from radiance 1 mirrored in the stone, after the grade.
const MIRROR: f64 = 0.0152;
/// The crescent's brightest point: 18/255 on the screen, as the brief has it.
const CRESCENT: f64 = 0.0085;
/// The cells' steps: `FLOOR * STEP^n`, too fine to see.
const FLOOR: f64 = 0.012;
const STEP: f64 = 1.16;
const LEVELS: usize = 50;
const WARM: [f32; 3] = [1.0, 0.975, 0.94];
const COOL: [f32; 3] = [0.86, 0.93, 1.0];

/// One soft box on the dome.
#[derive(Debug)]
struct Soft {
    /// Middle: degrees clockwise from three o'clock, and degrees down from overhead.
    at: [f64; 2],
    /// Half its size at full light, and how far it fades beyond that.
    half: [f64; 2],
    fade: [f64; 2],
    light: f64,
    cool: bool,
}

const fn soft(at: [f64; 2], half: [f64; 2], fade: [f64; 2], light: f64, cool: bool) -> Soft {
    Soft {
        at,
        half,
        fade,
        light,
        cool,
    }
}

const BOXES: [Soft; 13] = [
    // The key and its cool twin, for the barrel; two strips low behind it, for its crest.
    soft([-112.0, 43.0], [24.0, 3.0], [44.0, 8.0], 8.5, false),
    soft([-48.0, 46.0], [12.0, 4.0], [32.0, 10.0], 1.2, true),
    soft([-90.0, 79.0], [40.0, 3.0], [60.0, 6.0], 6.2, true),
    soft([-90.0, 118.0], [40.0, 6.0], [40.0, 16.0], 3.8, true),
    // Left, right and below: these light the shells, whose hollows face every way.
    soft([170.0, 40.0], [2.0, 1.0], [30.0, 17.0], 17.0, false),
    soft([214.0, 60.0], [2.0, 1.0], [22.0, 14.0], 10.0, false),
    soft([146.0, 70.0], [2.0, 1.0], [22.0, 12.0], 11.0, false),
    soft([10.0, 42.0], [2.0, 1.0], [24.0, 16.0], 9.0, true),
    soft([-24.0, 62.0], [2.0, 1.0], [22.0, 14.0], 5.4, true),
    soft([34.0, 72.0], [2.0, 1.0], [20.0, 12.0], 6.6, true),
    soft([116.0, 42.0], [2.0, 1.0], [30.0, 16.0], 9.6, false),
    soft([66.0, 54.0], [2.0, 1.0], [22.0, 14.0], 3.4, true),
    soft([92.0, 74.0], [8.0, 1.0], [34.0, 12.0], 3.8, false),
];

/// The light wanted on the face at `(x, y)`: a crescent hanging from the barrel, longest and
/// brightest at the left.
fn crescent(x: f64, y: f64) -> f64 {
    let u = (x + 650.0) / 1300.0;
    let depth = (y + 212.0) / (250.0 - 150.0 * u.clamp(0.0, 1.0));
    let along = (1.0 - (u / 1.154).clamp(0.0, 1.0)).powf(1.3);
    CRESCENT * (1.0 - ease(0.0, 1.0, depth)) * along * ease(-760.0, -560.0, x)
}

/// The point of the face that mirrors the dome's point `(y, h)` to the viewer.
fn mirrored(y: f64, h: f64) -> f64 {
    let (mut lo, mut hi) = (RAIL_Y, LEVEL_Y);
    for _ in 0..24 {
        let m = 0.5 * (lo + hi);
        let slope = (LEVEL_Y - m) / FALL_R;
        if m - (h - crown(m)) * (2.0 * slope.atan()).tan() > y {
            hi = m;
        } else {
            lo = m;
        }
    }
    0.5 * (lo + hi)
}

/// Light from the dome `down` degrees from overhead towards `az`, and whether it is cool. The
/// boxes are turned by `turn` degrees. `wide`: how much wider than the cockpit's the face is.
fn light(az: f64, down: f64, turn: f64, wide: f64) -> (f64, bool) {
    let (sin, cos) = down.to_radians().sin_cos();
    let [x, y, h] = [
        RADIUS * sin * az.to_radians().cos(),
        RADIUS * sin * az.to_radians().sin(),
        RADIUS * cos,
    ];
    let over_face = down < 36.0 && y < LEVEL_Y && x.abs() < 1200.0;
    let mut out = (0.0, false);
    if over_face {
        out.0 = crescent(x / wide, mirrored(y, h)) / MIRROR;
    }
    for b in &BOXES {
        let off = [(az - turn - b.at[0] + 180.0).rem_euclid(360.0) - 180.0, down - b.at[1]];
        let k: f64 = (0..2)
            .map(|i| 1.0 - ease(b.half[i], b.half[i] + b.fade[i], off[i].abs()))
            .product();
        if b.light * k > out.0 {
            out = (b.light * k, b.cool);
        }
    }
    out
}

fn mats() -> Vec<Mat> {
    let level = |tint: [f32; 3], name: &str, i: usize| {
        let strength = if i == 0 { 0.0 } else { FLOOR * STEP.powi(i as i32) };
        mat::emissive(tint, strength as f32).named(&format!("rack_light_{name}_{i}"))
    };
    (0..LEVELS)
        .map(|i| level(WARM, "warm", i))
        .chain((0..LEVELS).map(|i| level(COOL, "cool", i)))
        .collect()
}

/// The studio with its boxes turned by `turn` degrees (the lateral-G swing).
pub(super) fn dome(turn: f64, wide: f64) -> Part {
    let across = 240;
    // Finer overhead, where the face's crescent comes from.
    let downs: Vec<f64> = (0..54)
        .map(|i| 0.75 * f64::from(i))
        .chain((0..=74).map(|i| 40.5 + 1.5 * f64::from(i)))
        .collect();
    let mut m = Mesh::default();
    for d in &downs {
        let (sin, cos) = d.to_radians().sin_cos();
        for i in 0..across {
            let (s, c) = (1.5 * f64::from(i)).to_radians().sin_cos();
            m.verts
                .push([RADIUS * sin * c, RADIUS * sin * s, RADIUS * cos].map(|v| v as f32));
        }
    }
    for (j, w) in downs.windows(2).enumerate() {
        for i in 0..across {
            let (l, cool) = light(1.5 * (f64::from(i) + 0.5), 0.5 * (w[0] + w[1]), turn, wide);
            let level = ((l.max(1e-9) / FLOOR).ln() / STEP.ln())
                .round()
                .clamp(0.0, (LEVELS - 1) as f64) as usize;
            if level == 0 {
                continue;
            }
            let (a, b) = (j as u32 * across, i);
            let next = (b + 1) % across;
            m.faces.push(vec![a + b, a + across + b, a + across + next, a + next]);
            m.mats.push((level + if cool { LEVELS } else { 0 }) as u8);
        }
    }
    Part::mesh("studio", [0.0; 2], 0.0, m, mats())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crescent_fades_out_before_the_numerals() {
        assert!(crescent(-560.0, -212.0) > 0.007 && crescent(-560.0, -212.0) <= CRESCENT);
        // The gear and the speed stand from y -200 down to 50, the tiles right of x 60.
        for (x, y) in [(-320.0, 40.0), (-20.0, 0.0), (60.0, -50.0), (640.0, -150.0)] {
            assert!(crescent(x, y) < 0.0012, "{x}, {y}: {}", crescent(x, y));
        }
    }

    #[test]
    fn the_face_mirrors_the_point_it_was_painted_for() {
        for y in [-250.0, -180.0, -90.0, 0.0] {
            // The viewer looks straight down; the face there leans by its own slope.
            let lean = 2.0 * ((LEVEL_Y - y) / FALL_R).atan();
            let h = 8000.0;
            let hit = y - (h - crown(y)) * lean.tan();
            assert!((mirrored(hit, h) - y).abs() < 0.01, "{y}");
        }
    }

    #[test]
    fn turning_the_studio_moves_the_boxes_and_leaves_the_crescent() {
        let (rest, _) = light(170.0, 40.0, 0.0, 1.0);
        assert!((rest - BOXES[4].light).abs() < 1e-9);
        assert!((light(195.0, 40.0, 25.0, 1.0).0 - rest).abs() < 1e-9);
        assert_eq!(light(-100.0, 12.0, 0.0, 1.0), light(-100.0, 12.0, 25.0, 1.0));
        let d = dome(0.0, 1.0);
        assert_eq!(d.mats.len(), 2 * LEVELS);
    }
}
