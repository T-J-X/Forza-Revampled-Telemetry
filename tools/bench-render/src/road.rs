//! A road in perspective, the same quads drawn two ways: every one as a polygon with its own
//! paint, and as ribbons ([`Painter::ribbon`]).
use fh6_kit::{vec2, Color, ImageId, ImagePaint, Painter, Rect, RibbonNode, Shape, Vec2};

/// Cross-sections of the road, a metre apart.
const SECTIONS: usize = 201;
/// The strips it is made of: the two edges of each, in metres to the side and over the asphalt.
const STRIPS: [[(f32, f32); 2]; 8] = [
    [(-6.0, 0.0), (0.0, 0.0)],
    [(0.0, 0.0), (6.0, 0.0)],
    [(-8.0, 0.0), (-6.0, 0.0)],
    [(6.0, 0.0), (8.0, 0.0)],
    [(-6.6, 0.8), (-6.6, 0.0)],
    [(6.6, 0.8), (6.6, 0.0)],
    [(-7.2, 0.8), (-6.6, 0.8)],
    [(6.6, 0.8), (7.2, 0.8)],
];
// The scenarios' names say so.
const _: () = assert!(STRIPS.len() * (SECTIONS - 1) == 1600);

/// The road's cross-sections, strip by strip.
pub struct Road {
    strips: Vec<Vec<RibbonNode>>,
}

impl Road {
    /// A winding road that fills a dash 1,440 px wide.
    pub fn new() -> Self {
        let (mut x, mut z, mut heading) = (0.0_f32, 14.0_f32, 0.35_f32);
        let middle: Vec<(f32, f32, f32)> = (0..SECTIONS)
            .map(|i| {
                let here = (x, z, heading);
                x += heading.sin();
                z += heading.cos();
                heading += match i {
                    0..=29 => -0.004,
                    30..=74 => 0.030,
                    75..=129 => -0.040,
                    _ => 0.018,
                };
                here
            })
            .collect();
        let strips = STRIPS
            .iter()
            .enumerate()
            .map(|(lane, edges)| {
                let v = lane as f32 / STRIPS.len() as f32;
                middle
                    .iter()
                    .enumerate()
                    .map(|(i, &(x, z, heading))| {
                        let [a, b] =
                            edges.map(|(side, over)| see(x + side * heading.cos(), over, z - side * heading.sin()));
                        let u = i as f32 / SECTIONS as f32;
                        RibbonNode {
                            ends: [a.0, b.0],
                            depth: [a.1, b.1],
                            uv: [vec2(u, v), vec2(u, v + 0.125)],
                            tint: Color::WHITE,
                        }
                    })
                    .collect()
            })
            .collect();
        Self { strips }
    }

    /// Draws it with a light that moves along it.
    pub fn draw(&self, p: &mut Painter<'_>, image: ImageId, ribbons: bool, frame: usize) {
        let light = |i: usize| {
            let k = 0.4 + 0.3 * ((i as f32 - frame as f32) * 0.05).sin();
            Color::linear(k, 0.7 * k, 0.4 * k, 1.0)
        };
        for strip in &self.strips {
            if ribbons {
                p.ribbon(
                    image,
                    strip
                        .iter()
                        .enumerate()
                        .map(|(i, n)| RibbonNode { tint: light(i), ..*n }),
                );
                continue;
            }
            for (i, pair) in strip.windows(2).enumerate() {
                let [n, next] = pair else { continue };
                let quad = [n.ends[0], n.ends[1], next.ends[1], next.ends[0]];
                let bounds = Rect::from_points(quad[0], quad[1]).union(&Rect::from_points(quad[2], quad[3]));
                let paint = ImagePaint {
                    uv: Rect::from_points(n.uv[0], next.uv[1]),
                    tint: light(i),
                    ..ImagePaint::new(image, bounds)
                };
                p.fill(&Shape::Polygon { points: &quad }, paint);
            }
        }
    }
}

/// Where a point (metres to the right, up and ahead) stands on the dash, and how far away: from
/// 9 m over the road, looking 14 degrees down.
fn see(x: f32, y: f32, z: f32) -> (Vec2, f32) {
    let (sin, cos) = 0.24_f32.sin_cos();
    let depth = z * cos - (y - 9.0) * sin;
    let rise = (y - 9.0) * cos + z * sin;
    (vec2(900.0 * x / depth, -30.0 - 900.0 * rise / depth), depth)
}
