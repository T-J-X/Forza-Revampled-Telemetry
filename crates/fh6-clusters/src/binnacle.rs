//! What each dash asks of the car's own binnacle, and where it stands once the car has a fit
//! (`docs/design/SCRIM_FIT.md` §2c).
//!
//! TJX drives in the no-wheel cockpit and wants to see the dash, never the factory's dials
//! (2026-12-16). With a fit, carbon covers the whole binnacle and the dash is set into it, on its
//! own pane of black glass or in its own case.
//!
//! A dash that ships in the cockpit view adds its row to [`row`]:
//!
//! 1. `marks`: the bounds of everything it lights in all four review states (its race page too)
//!    with its logo zone and driver name, in local units;
//! 2. `least_scale`: the smallest size at which the glance gate still reads its gear (7:1) and
//!    every live figure (4.5:1), measured on its review renders scaled into a 4K frame;
//! 3. its [`Stand`]: a pane of black glass, a pane that follows its round dials, or the outline of
//!    the case it draws itself.
//!
//! A dash with no row keeps its own placement, over the carbon. The tests below hold every row
//! against the dash's committed goldens.

use crate::housing;
use fh6_core::binnacle::DashFace;
use fh6_core::config::AppConfig;
use fh6_core::theme::ClusterTheme;
use fh6_kit::scrim::{Seat, Stand};
use fh6_kit::{vec2, Layout, Piece, Rect, Shape, Vec2};
use std::f32::consts::FRAC_PI_2;

/// What a dash asks of the binnacle, and what it stands on there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    /// Its bounds and the least size it reads at.
    pub face: DashFace,
    /// What it meets the carbon with.
    pub stand: Stand,
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect {
        min: vec2(x0, y0),
        max: vec2(x1, y1),
    }
}

/// The least scale of a dash whose smallest live figure just passes the glance gate at its own
/// size: a smaller one needs a layout with fewer, larger figures.
const OWN_SIZE: f32 = 1.0;

/// The panel an AMG MBUX dash draws behind itself when the driver turns its housing on.
const SLAB: Rect = rect(-718.0, -318.0, 718.0, 238.0);
/// The slab's corner radius.
const SLAB_R: f32 = 18.0;

/// Bosch DDU's case, as it is rendered: 120 px top corners, 44 px bottom ones, and a top edge that
/// arches 10 px over the span between them.
const BOSCH_CASE: [Piece; 3] = [
    Piece::round_rect(rect(-405.0, -309.0, 405.0, 100.0), 120.0),
    Piece::round_rect(rect(-405.0, -100.0, 405.0, 232.0), 44.0),
    Piece::arc(vec2(0.0, 3747.25), 4054.25, 24.0, -FRAC_PI_2 - 0.070_15, 2.0 * 0.070_15),
];

/// Retro Cyber's surround: the A70's low strip with the raised part over its centre window.
const RETRO_CASE: [Piece; 2] = [
    Piece::round_rect(rect(-719.0, -193.0, 719.0, 231.0), 55.0),
    Piece::round_rect(rect(-571.0, -319.0, 361.0, -113.0), 55.0),
];
/// How far the notch where the two meet is filled.
const RETRO_FILLET: f32 = 10.0;

/// Valkyrie LMP1's carbon wheel face with the two shift light housings on its shoulders, clockwise
/// from the top right.
const VALKYRIE_CASE: [Vec2; 42] = [
    vec2(546.0, -300.0),
    vec2(560.0, -296.0),
    vec2(574.0, -290.0),
    vec2(588.0, -287.0),
    vec2(598.0, -285.0),
    vec2(604.0, -280.0),
    vec2(606.0, -266.0),
    vec2(642.0, -240.0),
    vec2(669.0, -220.0),
    vec2(688.0, -204.0),
    vec2(697.0, -190.0),
    vec2(700.0, -178.0),
    vec2(700.0, 102.0),
    vec2(694.0, 117.0),
    vec2(654.0, 150.0),
    vec2(608.0, 180.0),
    vec2(578.0, 200.0),
    vec2(547.0, 220.0),
    vec2(534.0, 229.0),
    vec2(520.0, 234.0),
    vec2(500.0, 238.0),
    vec2(-500.0, 238.0),
    vec2(-520.0, 234.0),
    vec2(-534.0, 229.0),
    vec2(-547.0, 220.0),
    vec2(-578.0, 200.0),
    vec2(-608.0, 180.0),
    vec2(-654.0, 150.0),
    vec2(-694.0, 117.0),
    vec2(-700.0, 102.0),
    vec2(-700.0, -178.0),
    vec2(-697.0, -190.0),
    vec2(-688.0, -204.0),
    vec2(-669.0, -220.0),
    vec2(-642.0, -240.0),
    vec2(-606.0, -266.0),
    vec2(-604.0, -280.0),
    vec2(-598.0, -285.0),
    vec2(-588.0, -287.0),
    vec2(-574.0, -290.0),
    vec2(-560.0, -296.0),
    vec2(-546.0, -300.0),
];

/// Porsche Analog's five tubes, to the outside of their bezels.
const PORSCHE_DIALS: [(Vec2, f32); 5] = [
    (vec2(-612.0, 16.0), 108.0),
    (vec2(-396.0, -8.0), 184.0),
    (vec2(0.0, -40.0), 248.0),
    (vec2(396.0, -8.0), 184.0),
    (vec2(612.0, 16.0), 108.0),
];

/// A dash on a pane of black glass.
fn pane(marks: Rect, least_scale: f32) -> Row {
    Row {
        face: face(marks, least_scale, false),
        stand: Stand::Pane(marks),
    }
}

/// A dash in its own case.
fn cased(marks: Rect, least_scale: f32, case: Shape<'static>) -> Row {
    Row {
        face: face(marks, least_scale, true),
        stand: Stand::Case(case),
    }
}

fn face(marks: Rect, least_scale: f32, own_case: bool) -> DashFace {
    DashFace {
        marks: (marks.min.x, marks.min.y, marks.max.x, marks.max.y),
        least_scale,
        own_case,
    }
}

/// `theme`'s row under `cfg` (its housing may be on or off); `None` for a dash without one.
#[must_use]
pub fn row(theme: ClusterTheme, cfg: &AppConfig) -> Option<Row> {
    let housed = housing::shown(cfg, theme);
    // An AMG MBUX dash with its slab on brings its own panel, as large as the envelope.
    let or_slab = |bare: Row| {
        if housed {
            cased(SLAB, bare.face.least_scale, Shape::round_rect(SLAB, SLAB_R))
        } else {
            bare
        }
    };
    Some(match theme {
        ClusterTheme::AmgMbuxSuperscreen => or_slab(pane(rect(-576.0, -297.0, 658.0, 226.0), 0.76)),
        ClusterTheme::AmgMbuxSupersport => or_slab(pane(rect(-714.0, -302.0, 716.0, 212.0), 0.78)),
        ClusterTheme::BoschDdu => cased(
            rect(-406.0, -319.0, 406.0, 234.0),
            0.60,
            Shape::Blob {
                pieces: &BOSCH_CASE,
                smooth: 0.0,
            },
        ),
        ClusterTheme::Gt7CockpitPro => pane(rect(-654.0, -303.0, 659.0, 194.0), 0.98),
        ClusterTheme::LiquidGlass => pane(rect(-696.0, -364.0, 697.0, 226.0), OWN_SIZE),
        ClusterTheme::PorscheAnalog => {
            let marks = rect(-720.0, -290.0, 720.0, 208.0);
            Row {
                face: face(marks, OWN_SIZE, false),
                stand: Stand::Dials(&PORSCHE_DIALS),
            }
        }
        ClusterTheme::RetroCyber => cased(
            rect(-720.0, -320.0, 720.0, 232.0),
            OWN_SIZE,
            Shape::Blob {
                pieces: &RETRO_CASE,
                smooth: RETRO_FILLET,
            },
        ),
        ClusterTheme::TeslaAdas => pane(rect(-596.0, -364.0, 604.0, 290.0), 0.88),
        ClusterTheme::ValkyrieLmp1 => {
            let marks = rect(-704.0, -300.0, 704.0, 240.0);
            if housed {
                cased(marks, 0.42, Shape::Polygon { points: &VALKYRIE_CASE })
            } else {
                // With its carbon face off the lights stand on glass.
                pane(marks, 0.42)
            }
        }
        ClusterTheme::VisionSpatialGlass => pane(rect(-704.0, -318.0, 704.0, 238.0), 0.42),
        _ => return None,
    })
}

/// Where a dash is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Its layout.
    pub layout: Layout,
    /// What it stands on (`fh6_kit::scrim::draw_seat`) when it is set into the car's own binnacle:
    /// nothing of it then stands outside the carbon. `None` where it keeps its own placement.
    pub seat: Option<Seat>,
    /// How far down the car's plate has to reach to hold it (`ScrimFit::holding`, 4K reference
    /// px); 0 where it keeps its own placement.
    pub plate_foot: f32,
}

impl Placed {
    /// A dash at its own placement, `own`.
    #[must_use]
    pub fn at(own: Layout) -> Self {
        Self {
            layout: own,
            seat: None,
            plate_foot: 0.0,
        }
    }
}

/// Where `theme` is drawn under `cfg`: set into the car's own binnacle in the cockpit of a car with
/// a fit and room for the dash's figures, else at `own` (`Layout::from_config`).
#[must_use]
pub fn place(theme: ClusterTheme, cfg: &AppConfig, own: Layout) -> Placed {
    let set_in = row(theme, cfg).and_then(|row| {
        let layout = own.in_binnacle(cfg, &row.face)?;
        Some(Placed {
            layout,
            seat: Some(Seat::new(row.stand, &layout)),
            plate_foot: layout.plate_foot(&row.face),
        })
    });
    set_in.unwrap_or(Placed::at(own))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::binnacle::{CARBON_PX, GLASS_CLEAR_PX};
    use fh6_core::{GaugeShape, Stencil};
    use fh6_kit::shape::blob_distance;
    use fh6_kit::{Tokens, View};
    use std::path::Path;

    const ROWS: [ClusterTheme; 10] = [
        ClusterTheme::AmgMbuxSuperscreen,
        ClusterTheme::AmgMbuxSupersport,
        ClusterTheme::BoschDdu,
        ClusterTheme::Gt7CockpitPro,
        ClusterTheme::LiquidGlass,
        ClusterTheme::PorscheAnalog,
        ClusterTheme::RetroCyber,
        ClusterTheme::TeslaAdas,
        ClusterTheme::ValkyrieLmp1,
        ClusterTheme::VisionSpatialGlass,
    ];
    /// How far a golden places a mark's edge, in local units: across one of its half-size pixels.
    const TEXEL: f32 = 2.0 * std::f32::consts::SQRT_2;

    /// The local units of every pixel a cockpit golden of `theme` lights to 24 of 255 or more. The
    /// goldens are half-size crops whose first pixel is local (-768, -368).
    fn lit(theme: ClusterTheme) -> Vec<Vec2> {
        let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/golden/images"));
        let mut points = Vec::new();
        for page in ["", "_race"] {
            for state in &crate::review::STATES {
                let file = dir.join(format!("{theme}{page}_{}.png", state.name));
                let Ok(bytes) = std::fs::read(&file) else {
                    assert!(page == "_race", "no golden {}", file.display());
                    continue;
                };
                let (w, _, rgba) = fh6_kit::images::decode_png(&bytes).expect("a golden decodes");
                for (i, px) in rgba.chunks_exact(4).enumerate() {
                    if px[..3].iter().any(|c| *c >= 24) {
                        let (x, y) = (i % w as usize, i / w as usize);
                        points.push(vec2(x as f32 + 0.5, y as f32 + 0.5) * 2.0 - vec2(768.0, 368.0));
                    }
                }
            }
        }
        points
    }

    fn layout(scale: f32) -> Layout {
        Layout::centered(vec2(1920.0, 1835.0), scale, (3840, 2160))
    }

    #[test]
    fn the_marks_and_the_glass_hold_everything_a_dash_lights() {
        let cfg = AppConfig::default();
        for theme in ROWS {
            let row = row(theme, &cfg).expect("a row");
            let (x0, y0, x1, y1) = row.face.marks;
            let points = lit(theme);
            assert!(points.len() > 1000, "{theme}: its goldens light almost nothing");
            for p in &points {
                assert!(
                    p.x > x0 && p.x < x1 && p.y > y0 && p.y < y1,
                    "{theme} lights {p:?}, outside its marks"
                );
            }
            // The corners are round: a mark near one must still have the glass's clearance, up to
            // the size of a golden's pixel.
            for scale in [row.face.least_scale, 1.0] {
                let seat = Seat::new(row.stand, &layout(scale));
                for p in &points {
                    let Some(d) = seat.glass_distance(*p) else { continue };
                    let clear = -d * scale;
                    assert!(
                        clear >= GLASS_CLEAR_PX - TEXEL * scale,
                        "{theme} at {scale}: {p:?} is {clear} px from the edge"
                    );
                }
            }
        }
    }

    #[test]
    fn a_dash_in_its_own_case_lights_nothing_outside_it() {
        let cfg = AppConfig::default();
        for (theme, pieces, smooth) in [
            (ClusterTheme::BoschDdu, &BOSCH_CASE[..], 0.0),
            (ClusterTheme::RetroCyber, &RETRO_CASE[..], RETRO_FILLET),
        ] {
            assert!(row(theme, &cfg).expect("a row").face.own_case, "{theme}");
            let mut deepest = f32::MAX;
            for p in lit(theme) {
                let d = blob_distance(pieces, smooth, p);
                assert!(d < TEXEL, "{theme} lights {p:?}, {d} px outside its case");
                deepest = deepest.min(-d.abs());
            }
            // The outline is the case's own edge, not a box round it: its rim lights along it.
            for (name, at) in [
                ("left", vec2(pieces[0].outline.bounds().min.x, 0.0)),
                ("right", vec2(pieces[0].outline.bounds().max.x, 0.0)),
            ] {
                let near = lit(theme).iter().any(|p| (*p - at).length() < 3.0 * TEXEL);
                assert!(near, "{theme}: nothing lit at the {name} edge of its case");
            }
            assert!(deepest < 0.0);
        }
    }

    #[test]
    fn every_row_reads_at_its_own_size() {
        let cfg = AppConfig::default();
        for theme in ROWS {
            let least = row(theme, &cfg).expect("a row").face.least_scale;
            assert!((0.3..=1.0).contains(&least), "{theme}: least scale {least}");
        }
    }

    /// A car with a wide opening high in the frame: room for every dash at its own size.
    fn fitted() -> AppConfig {
        let body = GaugeShape::round_rect(1078.0, 1345.0, 2762.0, 1800.0, 4.0);
        AppConfig {
            oem_gauge_shapes: Stencil::from_shapes(&[body]),
            ..AppConfig::default()
        }
    }

    #[test]
    fn a_fit_sets_the_dash_in_on_its_own_glass_or_case() {
        let tokens = Tokens::default();
        let cfg = fitted();
        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
        for theme in ROWS {
            let placed = place(theme, &cfg, own);
            let seat = placed.seat.unwrap_or_else(|| panic!("{theme} is not set in"));
            let face = row(theme, &cfg).expect("a row").face;
            assert_eq!(matches!(seat.stand, Stand::Case(_)), face.own_case, "{theme}");
            // The plate holds it, and never ends above the dash's own foot.
            let foot = placed.layout.to_target(vec2(0.0, face.marks.3)).y;
            assert!(
                (placed.plate_foot - foot - face.clear_px() - CARBON_PX).abs() < 0.01,
                "{theme}"
            );
        }
        // Without a fit, and for a dash with no row, nothing moves.
        let bare = AppConfig::default();
        let own = Layout::from_config(&bare, &tokens, View::Cockpit, (3840, 2160));
        let placed = place(ClusterTheme::LiquidGlass, &bare, own);
        assert_eq!(placed, Placed::at(own));
        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
        assert!(place(ClusterTheme::Gt7HoodPro, &cfg, own).seat.is_none());
    }

    #[test]
    fn a_housing_the_driver_turns_on_or_off_changes_the_row() {
        let mut cfg = fitted();
        assert!(!row(ClusterTheme::AmgMbuxSupersport, &cfg).unwrap().face.own_case);
        housing::set(&mut cfg, ClusterTheme::AmgMbuxSupersport, true);
        let slab = row(ClusterTheme::AmgMbuxSupersport, &cfg).unwrap().face;
        assert!(slab.own_case && slab.marks == (SLAB.min.x, SLAB.min.y, SLAB.max.x, SLAB.max.y));
        assert!(row(ClusterTheme::ValkyrieLmp1, &cfg).unwrap().face.own_case);
        housing::set(&mut cfg, ClusterTheme::ValkyrieLmp1, false);
        assert!(!row(ClusterTheme::ValkyrieLmp1, &cfg).unwrap().face.own_case);
    }
}
