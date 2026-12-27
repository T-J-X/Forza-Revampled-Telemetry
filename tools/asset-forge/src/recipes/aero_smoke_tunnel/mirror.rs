//! What the car's glass mirrors: the studio's ceiling, a picture from ComfyUI that hangs over the
//! scene. Porsche's photo of the clay model on the mill (R12) shows the rows of ceiling lights lying
//! across its screens. The camera looks straight down on a height field, so the mirrored ray has a
//! closed form and Blender does not have to know the ceiling.
use super::car;

/// Height of the ceiling over the car and width of the picture on it, in the car's px of 19.05 mm:
/// 4.6 m and 14 m.
const CEILING: f64 = 240.0;
const PICTURE: f64 = 735.0;

/// Reflectance of clean glass seen straight on.
const F0: f64 = 0.04;

/// One look into the glass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glint {
    /// Where the ray meets the ceiling, as a fraction of the picture's width and height; outside
    /// 0 to 1 it meets the picture's mirrored neighbour.
    pub at: [f64; 2],
    /// Share of the ceiling's light that comes back.
    pub share: f64,
}

/// What a point of the car sees in its glass, in the car's own px, with the ceiling turned by
/// `turn` degrees. `None` where there is no glass in sight.
#[must_use]
pub fn glint(x: f64, y: f64, turn: f64) -> Option<Glint> {
    if car::glass(x, y).min(car::body(x, y)) <= 0.0 || car::wing(x, y).max(car::mirror(x, y)) > 0.0 {
        return None;
    }
    let e = 0.3;
    let slope_x = (car::height(x + e, y) - car::height(x - e, y)) / (2.0 * e);
    let slope_y = (car::height(x, y + e) - car::height(x, y - e)) / (2.0 * e);
    // The normal is (-slope_x, -slope_y, 1) · nz; the ray leaves along 2 nz n - z.
    let nz = 1.0 / (1.0 + slope_x * slope_x + slope_y * slope_y).sqrt();
    let up = 2.0 * nz * nz - 1.0;
    let share = F0 + (1.0 - F0) * (1.0 - nz).powi(5);
    if up < 0.08 {
        // Steeper than about 43°: it sees the dark walls.
        return Some(Glint {
            at: [0.5; 2],
            share: 0.0,
        });
    }
    let run = CEILING * 2.0 * nz * nz / up;
    let (u, v) = (x - slope_x * run, y - slope_y * run);
    let (s, c) = turn.to_radians().sin_cos();
    Some(Glint {
        at: [(u * c + v * s) / PICTURE + 0.5, (v * c - u * s) / PICTURE + 0.5],
        share,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_glass_mirrors_and_both_sides_mirror_alike() {
        let (mut seen, mut lit) = (0, 0);
        for i in -118..118 {
            for j in 0..48 {
                let (x, y) = (f64::from(j) + 0.31, f64::from(i));
                let (left, right) = (glint(-x, y, 0.0), glint(x, y, 0.0));
                assert_eq!(left.is_some(), right.is_some(), "at {x}, {y}");
                assert_eq!(
                    right.is_some(),
                    car::glass(x, y).min(car::body(x, y)) > 0.0 && car::wing(x, y).max(car::mirror(x, y)) <= 0.0
                );
                if let (Some(l), Some(r)) = (left, right) {
                    seen += 1;
                    lit += usize::from(r.share > 0.0);
                    assert!((l.at[0] + r.at[0] - 1.0).abs() < 1.0e-9 && (l.at[1] - r.at[1]).abs() < 1.0e-9);
                    assert!((0.0..=1.0).contains(&r.share));
                }
            }
        }
        assert!(lit * 10 > seen * 7, "{lit} of {seen} points of glass see the ceiling");
    }

    #[test]
    fn a_turned_ceiling_turns_under_the_ray() {
        // The top of the windscreen, where the glass is nearly level.
        let (a, b) = (glint(4.0, -18.0, 0.0), glint(4.0, -18.0, 90.0));
        let (Some(a), Some(b)) = (a, b) else {
            panic!("glass at the top of the windscreen");
        };
        assert!((b.at[0] - a.at[1]).abs() < 1.0e-9 && (b.at[1] + a.at[0] - 1.0).abs() < 1.0e-9);
    }
}
