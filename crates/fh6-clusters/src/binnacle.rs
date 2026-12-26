//! What each dash asks of the car's own binnacle, and where it stands once the car has a fit
//! (`docs/design/SCRIM_FIT.md` §2c).
//!
//! TJX drives in the no-wheel cockpit and wants to see the dash, never the factory's dials
//! (2026-12-16). With a fit, one plate covers the whole binnacle and the dash is set into it, on its
//! own pane of black glass or in its own case. A dash that this car's opening is too small for, and
//! every dash in a car with no fit, keeps its own size and place on the same glass or case, and the
//! plate grows round it. Nothing it lights ever stands on bare carbon. On a black plate, which is the
//! dash's own ground already, it needs neither glass nor a gap round its case.
//!
//! What the plate is made of is the dash's own too, until the driver picks a cover for all of them
//! ([`own_cover`]): black glass for a dash that is a pane of glass itself, carbon for one with a case
//! or bezels, unless they are carbon themselves.
//!
//! A dash that ships in the cockpit view adds its row to [`row`]:
//!
//! 1. `marks`: the bounds of everything it lights in all four review states (its race page too)
//!    with its logo zone and driver name, in local units;
//! 2. `least_scale`: the smallest size at which the glance gate still reads its gear (7:1) and
//!    every live figure (4.5:1), measured on its review renders scaled into a 4K frame;
//! 3. its [`Stand`]: a pane of black glass, a pane that follows its round dials, or the outline of
//!    the case it draws itself. A pane brings black glass over the whole binnacle and the other two
//!    carbon, unless its [`Row::cover`] says otherwise;
//! 4. if it has one, its compact layout ([`Row::or_compact`]) for the openings its full layout is too
//!    small to read in: a second drawing with fewer, larger figures, which the dash draws when
//!    [`Layout::compact`] is set.
//!
//! A dash with no row stands on glass as large as the view's envelope. The tests below hold every row
//! against the dash's committed goldens.

use crate::{catalog, housing};
use fh6_core::binnacle::{dials_covered, dimmed, DashFace, CARBON_PX, CARBON_ROUND_PX};
use fh6_core::config::{AppConfig, ScrimStyle};
use fh6_core::theme::ClusterTheme;
use fh6_core::ScrimFit;
use fh6_kit::scrim::{Seat, Stand};
use fh6_kit::{vec2, Layout, Piece, Rect, Shape, Vec2, View};
use std::f32::consts::FRAC_PI_2;

/// What a dash asks of the binnacle, and what it stands on there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    /// Its bounds and the least size it reads at.
    pub face: DashFace,
    /// What it meets the carbon with.
    pub stand: Stand,
    /// The cover it brings: see [`own_cover`].
    pub cover: ScrimStyle,
    /// It stands on nothing over a display that is only dimmed ([`Row::bare_when_dimmed`]).
    pub bare: bool,
    /// The face and the stand of its compact layout.
    pub compact: Option<(DashFace, Stand)>,
}

impl Row {
    /// This row with `compact` as the dash's compact layout.
    #[must_use]
    pub fn or_compact(self, compact: Row) -> Self {
        Self {
            compact: Some((compact.face, compact.stand)),
            ..self
        }
    }

    /// This row for a dash that flows well with nothing behind it over a display that is only
    /// dimmed. On the plate it stands on its glass or in its case all the same.
    #[must_use]
    pub fn bare_when_dimmed(self) -> Self {
        Self { bare: true, ..self }
    }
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

/// Retro Cyber's surround, 12 px outside its lens as the dash draws it: the A70's low strip with the
/// raised part over its centre window.
const RETRO_CASE: [Piece; 2] = [
    Piece::round_rect(rect(-712.0, -184.0, 712.0, 222.0), 48.0),
    Piece::round_rect(rect(-562.0, -316.0, 352.0, -80.0), 48.0),
];
/// How far the notch where the two meet is filled.
const RETRO_FILLET: f32 = 24.0;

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

/// The right half of the Bugatti Tourbillon's milled casting, from the top of the arch down to the middle of its lower
/// edge, traced on its plate; the left half is its mirror.
const BUGATTI_HALF: [(f32, f32); 37] = [
    (0.0, -306.4),
    (33.4, -304.4),
    (64.4, -298.9),
    (120.1, -279.9),
    (162.9, -260.4),
    (198.1, -240.4),
    (257.6, -203.4),
    (304.9, -171.4),
    (365.1, -133.4),
    (414.6, -98.4),
    (434.1, -82.4),
    (450.1, -66.1),
    (463.6, -48.6),
    (476.9, -27.1),
    (487.9, -3.6),
    (493.9, 15.6),
    (500.4, 44.4),
    (502.4, 65.9),
    (498.4, 96.1),
    (489.9, 124.6),
    (479.4, 147.6),
    (464.6, 169.6),
    (448.4, 187.1),
    (429.6, 200.4),
    (408.6, 209.9),
    (382.1, 216.4),
    (364.4, 218.4),
    (341.4, 218.9),
    (310.4, 214.9),
    (289.6, 210.4),
    (254.1, 199.9),
    (181.6, 188.9),
    (164.9, 182.9),
    (119.1, 161.9),
    (62.6, 145.4),
    (44.9, 143.4),
    (0.0, 144.4),
];

/// The whole casting: that half, and its mirror back up.
const BUGATTI_CASE: [Vec2; 2 * BUGATTI_HALF.len() - 2] = {
    let last = BUGATTI_HALF.len() - 1;
    let mut points = [vec2(0.0, 0.0); 2 * BUGATTI_HALF.len() - 2];
    let mut i = 0;
    while i <= last {
        let (x, y) = BUGATTI_HALF[i];
        points[i] = vec2(x, y);
        if i > 0 && i < last {
            points[2 * last - i] = vec2(-x, y);
        }
        i += 1;
    }
    points
};
/// Its three dials without the casting, to the outside of their rims.
const BUGATTI_DIALS: [(Vec2, f32); 3] = [
    (vec2(0.0, -76.0), 221.0),
    (vec2(-350.0, 64.0), 152.0),
    (vec2(350.0, 64.0), 147.0),
];
/// The left half of T.50 Floodlit's housing, from the key block on the pod's crown down to the
/// pod's foot: the pod, the leather brow, the switches and the suede bar. Its corners lie on the
/// parts' own edge or up to 2.4 px inside it, so the dark gap round it never shows as a line on the
/// carbon.
const T50_LEFT: [Vec2; 55] = [
    vec2(-21.0, -315.0),
    vec2(-78.0, -302.0),
    vec2(-114.0, -288.0),
    vec2(-147.0, -269.0),
    vec2(-201.0, -284.0),
    vec2(-252.0, -291.0),
    vec2(-369.0, -287.0),
    vec2(-504.0, -275.0),
    vec2(-594.0, -261.0),
    vec2(-651.0, -247.0),
    vec2(-681.0, -234.0),
    vec2(-702.0, -220.0),
    vec2(-719.0, -203.0),
    vec2(-732.0, -182.0),
    vec2(-739.0, -161.0),
    vec2(-741.0, -125.0),
    vec2(-735.0, -107.0),
    vec2(-723.0, -99.0),
    vec2(-693.0, -98.0),
    vec2(-686.0, -90.0),
    vec2(-704.0, -63.0),
    vec2(-707.0, -45.0),
    vec2(-715.0, -30.0),
    vec2(-715.0, -18.0),
    vec2(-700.0, 1.0),
    vec2(-700.0, 7.0),
    vec2(-716.0, 24.0),
    vec2(-721.0, 39.0),
    vec2(-734.0, 52.0),
    vec2(-737.0, 67.0),
    vec2(-733.0, 79.0),
    vec2(-719.0, 89.0),
    vec2(-695.0, 87.0),
    vec2(-689.0, 96.0),
    vec2(-710.0, 126.0),
    vec2(-722.0, 149.0),
    vec2(-722.0, 161.0),
    vec2(-714.0, 173.0),
    vec2(-702.0, 179.0),
    vec2(-684.0, 179.0),
    vec2(-675.0, 182.0),
    vec2(-636.0, 183.0),
    vec2(-631.0, 188.0),
    vec2(-631.0, 197.0),
    vec2(-639.0, 203.0),
    vec2(-639.0, 215.0),
    vec2(-644.0, 221.0),
    vec2(-734.0, 222.0),
    vec2(-740.0, 229.0),
    vec2(-733.0, 253.0),
    vec2(-725.0, 259.0),
    vec2(-257.0, 259.0),
    vec2(-245.0, 253.0),
    vec2(-221.0, 217.0),
    vec2(-218.0, 215.0),
];
/// T.50 Floodlit's housing: [`T50_LEFT`] and its mirror image.
const T50_CASE: [Vec2; 110] = both_sides(&T50_LEFT);

/// `half` and then its mirror image, back the way it came.
const fn both_sides<const N: usize, const M: usize>(half: &[Vec2; N]) -> [Vec2; M] {
    const { assert!(M == 2 * N, "a mirrored outline has twice the corners") };
    let mut all = [half[0]; M];
    let mut i = 0;
    while i < N {
        all[i] = half[i];
        all[M - 1 - i] = vec2(-half[i].x, half[i].y);
        i += 1;
    }
    all
}

/// Porsche Analog's five tubes, to the outside of their bezels.
const PORSCHE_DIALS: [(Vec2, f32); 5] = [
    (vec2(-612.0, 16.0), 108.0),
    (vec2(-396.0, -8.0), 184.0),
    (vec2(0.0, -40.0), 248.0),
    (vec2(396.0, -8.0), 184.0),
    (vec2(612.0, 16.0), 108.0),
];

/// A dash that is a pane of black glass, under which the glass fills the binnacle.
fn pane(marks: Rect, least_scale: f32) -> Row {
    Row {
        face: face(marks, least_scale, false),
        stand: Stand::Pane(marks),
        cover: ScrimStyle::BlackOled,
        bare: false,
        compact: None,
    }
}

/// A dash in its own case, set into the carbon.
fn cased(marks: Rect, least_scale: f32, case: Shape<'static>) -> Row {
    Row {
        face: face(marks, least_scale, true),
        stand: Stand::Case(case),
        cover: ScrimStyle::PLAIN,
        bare: false,
        compact: None,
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
    // An AMG MBUX dash with its slab on brings its own panel, as large as the envelope. It is a
    // screen all the same: no carbon round it.
    let or_slab = |bare: Row| {
        if housed {
            Row {
                cover: bare.cover,
                compact: bare.compact,
                ..cased(SLAB, bare.face.least_scale, Shape::round_rect(SLAB, SLAB_R))
            }
        } else {
            bare
        }
    };
    Some(match theme {
        ClusterTheme::AmgMbuxSuperscreen => or_slab(pane(rect(-576.0, -297.0, 688.0, 226.0), 0.76)),
        ClusterTheme::AmgMbuxSupersport => or_slab(pane(rect(-716.0, -302.0, 716.0, 212.0), 0.78)),
        ClusterTheme::BoschDdu => cased(
            rect(-406.0, -319.0, 406.0, 234.0),
            0.60,
            Shape::Blob {
                pieces: &BOSCH_CASE,
                smooth: 0.0,
            },
        ),
        ClusterTheme::BugattiTourbillon => {
            let marks = rect(-506.0, -310.0, 506.0, 223.0);
            if housed {
                cased(marks, OWN_SIZE, Shape::Polygon { points: &BUGATTI_CASE })
            } else {
                // With its casting off it is three dials in their own rims, at the same size and place.
                Row {
                    face: face(marks, OWN_SIZE, false),
                    stand: Stand::Dials(&BUGATTI_DIALS),
                    cover: ScrimStyle::PLAIN,
                    bare: false,
                    compact: None,
                }
            }
        }
        ClusterTheme::CarplayIsland => {
            pane(rect(-717.0, -312.0, 717.0, 241.0), 0.72).or_compact(pane(rect(-583.0, -267.0, 583.0, 269.0), 0.43))
        }
        ClusterTheme::Gt7CockpitPro => pane(rect(-654.0, -303.0, 662.0, 194.0), 0.98),
        // Its box is as wide on the right as on the left, where the G-meter hangs.
        ClusterTheme::KoenigseggGyro => {
            pane(rect(-608.0, -315.0, 608.0, 240.0), 0.82).or_compact(pane(rect(-600.0, -258.0, 600.0, 258.0), 0.42))
        }
        ClusterTheme::LiquidGlass => pane(rect(-696.0, -364.0, 697.0, 226.0), OWN_SIZE),
        ClusterTheme::PorscheAnalog => {
            let marks = rect(-720.0, -290.0, 720.0, 208.0);
            Row {
                face: face(marks, OWN_SIZE, false),
                stand: Stand::Dials(&PORSCHE_DIALS),
                cover: ScrimStyle::PLAIN,
                bare: false,
                compact: None,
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
        ClusterTheme::T50Floodlit => {
            if housed {
                let marks = rect(-744.0, -318.0, 744.0, 263.0);
                cased(marks, OWN_SIZE, Shape::Polygon { points: &T50_CASE })
            } else {
                // Without its housing the dial, its limiter lamp and the two screens stand on glass.
                pane(rect(-620.0, -308.0, 620.0, 195.0), OWN_SIZE)
            }
        }
        ClusterTheme::TeslaAdas => pane(rect(-596.0, -364.0, 604.0, 290.0), 0.88),
        ClusterTheme::ValkyrieLmp1 => {
            let marks = rect(-704.0, -300.0, 704.0, 240.0);
            if housed {
                // Its own carbon only (Lead · Design, 2026-12-16): none of the plate's beside it.
                Row {
                    cover: ScrimStyle::BlackOled,
                    ..cased(marks, 0.42, Shape::Polygon { points: &VALKYRIE_CASE })
                }
            } else {
                // With its carbon face off the lights stand on glass.
                pane(marks, 0.42)
            }
        }
        ClusterTheme::VisionSpatialGlass => pane(rect(-704.0, -318.0, 704.0, 238.0), 0.42),
        _ => return None,
    })
}

/// True for a head-up dash: it floats above the binnacle and stands on nothing.
fn floats(theme: ClusterTheme) -> bool {
    catalog::entry(theme).is_some_and(|dash| dash.views.raised_hud)
}

/// The cover `theme` brings to the cockpit itself, drawn while the driver leaves the choice to it
/// ([`ScrimStyle::ClusterOwn`]). A screen gets one pane of black glass over the whole binnacle, with
/// no frame, carbon or fasteners, a dash with a case or bezels is set into the carbon plate, and one
/// that is carbon itself stands on black (Lead · Design, 2026-12-15 to 12-22; the list is in
/// `docs/design/SCRIM_FIT.md` §2c). So does one without a row, such as a head-up dash: carbon's flakes
/// would shine through its glass behind the small print.
#[must_use]
pub fn own_cover(theme: ClusterTheme, cfg: &AppConfig) -> ScrimStyle {
    row(theme, cfg).map_or(ScrimStyle::BlackOled, |row| row.cover)
}

/// What the scrim draws behind a dash.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Behind {
    /// What the driver's settings and the view ask for; a plate that is not whole is soft black.
    Scrim,
    /// The car's own display, only dimmed, with the dash over it on its own ground: plain black with
    /// a soft edge, dark enough that nothing on the display can be read ([`dimmed`]).
    Dimmed,
    /// The plate over the car's dials, reaching round this box at least (`(x0, y0, x1, y1)`, 4K
    /// reference px, [`ScrimFit::holding`]): the dash stands on it.
    Plate((f32, f32, f32, f32)),
}

/// Where a dash is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Its layout.
    pub layout: Layout,
    /// What it stands on, in the carbon or over a display that is only dimmed
    /// (`fh6_kit::scrim::draw_seat`). `None` on a solid black plate, which is its ground already, for
    /// a dash that floats or needs nothing, outside the cockpit, and with no cover at all.
    pub seat: Option<Seat>,
    /// What the scrim draws behind it.
    pub behind: Behind,
    /// What the scrim is made of there: the driver's pick or the dash's own ([`own_cover`]). `None`
    /// leaves the scrim's own.
    pub cover: Option<ScrimStyle>,
}

impl Placed {
    /// A dash at its own placement, `own`, with the scrim as it is.
    #[must_use]
    pub fn at(own: Layout) -> Self {
        Self {
            layout: own,
            seat: None,
            behind: Behind::Scrim,
            cover: None,
        }
    }

    /// True where the dash stands on the plate over the car's dials.
    #[must_use]
    pub fn on_plate(&self) -> bool {
        matches!(self.behind, Behind::Plate(_))
    }

    /// `fit` (`placement::scrim`) as this dash needs it.
    #[must_use]
    pub fn scrim(&self, fit: ScrimFit) -> ScrimFit {
        let cover = self.cover.unwrap_or(fit.style);
        // A display that is only dimmed is darkened with plain black, whatever the plate is made of.
        let thin = fit.opacity > 0.0 && fit.opacity < 1.0;
        let fit = ScrimFit {
            style: if thin && cover.is_plate() {
                ScrimStyle::SoftShadow
            } else {
                cover
            },
            ..fit
        };
        match self.behind {
            Behind::Scrim => fit,
            Behind::Dimmed => ScrimFit {
                opacity: dimmed(fit.opacity),
                ..fit
            },
            Behind::Plate(around) => fit.holding(around),
        }
    }

    /// The cap on the wheel-void pool behind `theme` (`fh6_kit::scrim::pools`): none under a dash
    /// that stands on the plate, a softer one behind a Retro dash, which has its own dark housing.
    #[must_use]
    pub fn void_cap(&self, theme: ClusterTheme) -> f32 {
        let retro = |dash: &catalog::CatalogEntry| dash.category == catalog::Category::Retro;
        if self.on_plate() {
            0.0
        } else if catalog::entry(theme).is_some_and(retro) {
            fh6_kit::scrim::POOL_HOUSED_CAP
        } else {
            1.0
        }
    }
}

/// Where `theme` is drawn under `cfg`, and on what. In the cockpit, with the factory's dials covered,
/// it is set into the car's own binnacle if the car has a fit and room for the dash's figures (its
/// full layout, or else its compact one). Otherwise it keeps `own` (`placement::layout`), and the
/// plate grows round it. Over a display that is only dimmed it keeps `own` on the same ground, and
/// the cover is plain black ([`Behind::Dimmed`]). A head-up dash floats above the binnacle and is
/// left alone.
#[must_use]
pub fn place(theme: ClusterTheme, cfg: &AppConfig, own: Layout) -> Placed {
    let cover = cfg.oem_dash_style.or_own(own_cover(theme, cfg));
    let shown = cover != ScrimStyle::Off && cfg.oem_dash_opaque_pct > 0;
    if own.view != View::Cockpit || floats(theme) || !shown {
        return Placed {
            cover: Some(cover),
            ..Placed::at(own)
        };
    }
    // A dash with no row could light any part of its envelope.
    let row = row(theme, cfg).unwrap_or_else(|| pane(own.envelope, OWN_SIZE));
    if dials_covered(cfg) {
        place_row(&row, cfg, own)
    } else {
        place_dimmed(&row, cover, own)
    }
}

/// [`place`] for a dash over the car's own display when that is only dimmed, or under the dome.
fn place_dimmed(row: &Row, cover: ScrimStyle, own: Layout) -> Placed {
    Placed {
        layout: own,
        seat: (!row.bare).then(|| Seat::new(row.stand, &own)),
        behind: Behind::Dimmed,
        cover: Some(cover),
    }
}

/// [`place`] for a dash that stands on the plate, in the cockpit with the factory dials covered.
fn place_row(row: &Row, cfg: &AppConfig, own: Layout) -> Placed {
    let cover = cfg.oem_dash_style.or_own(row.cover);
    let on = |layout: Layout, face: &DashFace, stand: Stand, carbon: f32| Placed {
        layout,
        seat: cover.is_carbon().then(|| Seat::new(stand, &layout)),
        behind: Behind::Plate(layout.plate_box(face, carbon)),
        cover: Some(cover),
    };
    let set_in = |face: &DashFace, stand: Stand, compact: bool| {
        let layout = own.in_binnacle(cfg, face)?;
        Some(on(Layout { compact, ..layout }, face, stand, CARBON_PX))
    };
    set_in(&row.face, row.stand, false)
        .or_else(|| row.compact.and_then(|(face, stand)| set_in(&face, stand, true)))
        .unwrap_or_else(|| on(own, &row.face, row.stand, CARBON_ROUND_PX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::binnacle::{DIM_LEAST, GLASS_CLEAR_PX};
    use fh6_core::stencil::{fill_half, MEASURED_CARS};
    use fh6_core::{FitView, GaugeShape, Stencil};
    use fh6_kit::scrim::{fastener_centres, plate_fuse, plate_pieces, FASTENER, FASTENER_CLEAR};
    use fh6_kit::shape::{blob_distance, polygon_distance};
    use fh6_kit::Tokens;
    use std::path::Path;

    const ROWS: [ClusterTheme; 13] = [
        ClusterTheme::AmgMbuxSuperscreen,
        ClusterTheme::AmgMbuxSupersport,
        ClusterTheme::BoschDdu,
        ClusterTheme::BugattiTourbillon,
        ClusterTheme::Gt7CockpitPro,
        ClusterTheme::KoenigseggGyro,
        ClusterTheme::LiquidGlass,
        ClusterTheme::PorscheAnalog,
        ClusterTheme::RetroCyber,
        ClusterTheme::T50Floodlit,
        ClusterTheme::TeslaAdas,
        ClusterTheme::ValkyrieLmp1,
        ClusterTheme::VisionSpatialGlass,
    ];
    /// How far a golden places a mark's edge, in local units: across one of its half-size pixels.
    const TEXEL: f32 = 2.0 * std::f32::consts::SQRT_2;

    /// The local units of every pixel a cockpit golden of `theme` lights to `least` of 255 or more.
    /// The goldens are half-size crops whose first pixel is local (-768, -368).
    fn lit(theme: ClusterTheme, least: u8) -> Vec<Vec2> {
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
                    if px[..3].iter().any(|c| *c >= least) {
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
            let points = lit(theme, 24);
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
            for p in lit(theme, 24) {
                let d = blob_distance(pieces, smooth, p);
                assert!(d < TEXEL, "{theme} lights {p:?}, {d} px outside its case");
            }
            // The outline is the case's own edge, not a box round it: its rim lights along it, faintly
            // on the side away from the key.
            let rim = lit(theme, 10);
            for (name, at) in [
                ("left", vec2(pieces[0].outline.bounds().min.x, 0.0)),
                ("right", vec2(pieces[0].outline.bounds().max.x, 0.0)),
            ] {
                let near = rim.iter().any(|p| (*p - at).length() < 3.0 * TEXEL);
                assert!(near, "{theme}: nothing lit at the {name} edge of its case");
            }
        }
    }

    /// The Bugatti's plate with its outside frame and without: its metal fills what it stands on up to the edge and
    /// ends there, so neither a strip of the car's display nor a wide gap shows beside it.
    #[test]
    fn the_bugattis_metal_ends_where_its_stand_does() {
        let mut cfg = AppConfig::default();
        for (framed, plate) in [(true, "plate_cockpit_k0"), (false, "plate_open_k0")] {
            housing::set(&mut cfg, ClusterTheme::BugattiTourbillon, framed);
            let row = row(ClusterTheme::BugattiTourbillon, &cfg).expect("a row");
            let outside = |p: Vec2| match row.stand {
                Stand::Case(Shape::Polygon { points }) => polygon_distance(points, p),
                Stand::Dials(dials) => dials
                    .iter()
                    .map(|(c, r)| (p - *c).length() - r)
                    .fold(f32::MAX, f32::min),
                stand => panic!("the Bugatti on {stand:?}"),
            };
            assert_eq!(row.face.own_case, framed, "{plate}");
            let file = Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/clusters/bugatti_tourbillon"
            ))
            .join(plate)
            .with_extension("png");
            let png = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            let (w, _, rgba) = fh6_kit::images::decode_png(&png).expect("a plate decodes");
            for (i, px) in rgba.chunks_exact(4).enumerate() {
                let p = vec2((i % w as usize) as f32 + 0.5, (i / w as usize) as f32 + 0.5) * 0.5 - vec2(720.0, 320.0);
                let d = outside(p);
                assert!(
                    px[3] < 128 || d < 1.5,
                    "{plate}: metal at {p:?}, {d} px outside its stand"
                );
                assert!(
                    px[3] >= 128 || d > -1.5,
                    "{plate}: a hole at {p:?}, {} px inside its stand",
                    -d
                );
            }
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

    /// Every style that covers the dials with a plate.
    fn plates() -> impl Iterator<Item = ScrimStyle> {
        ScrimStyle::ALL.into_iter().filter(|style| style.is_plate())
    }

    /// The plate behind `placed`, before the car moves.
    fn plate(placed: &Placed, cfg: &AppConfig) -> Stencil {
        let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
        placed.scrim(fh6_kit::scrim::pinned(fit, &placed.layout)).stencil
    }

    /// A car with these dials under carbon, whichever dash is on. An empty stencil is no fit.
    fn on_carbon(oem_gauge_shapes: Stencil) -> AppConfig {
        AppConfig {
            oem_gauge_shapes,
            oem_dash_style: ScrimStyle::PLAIN,
            ..AppConfig::default()
        }
    }

    /// A car with a wide opening high in the frame: room for every dash at its own size.
    fn fitted() -> AppConfig {
        let body = GaugeShape::round_rect(1078.0, 1345.0, 2762.0, 1800.0, 4.0);
        on_carbon(Stencil::from_shapes(&[body]))
    }

    #[test]
    fn a_fit_sets_the_dash_in_on_its_own_glass_or_case() {
        let tokens = Tokens::default();
        let cfg = fitted();
        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
        for theme in ROWS {
            let placed = place(theme, &cfg, own);
            let seat = placed.seat.unwrap_or_else(|| panic!("{theme} stands on nothing"));
            let face = row(theme, &cfg).expect("a row").face;
            assert_eq!(matches!(seat.stand, Stand::Case(_)), face.own_case, "{theme}");
            assert!(
                (placed.layout.scale - 1.0).abs() < 1e-4,
                "{theme} has room at its own size"
            );
            assert_ne!(placed.layout, own, "{theme} is not set in");
            // The plate holds it, and never ends above the dash's own foot.
            let foot = placed.layout.to_target(vec2(0.0, face.marks.3)).y;
            let Behind::Plate((_, _, _, end)) = placed.behind else {
                panic!("{theme} has no plate behind it");
            };
            assert!((end - foot - face.clear_px() - CARBON_PX).abs() < 0.01, "{theme}");
            // Whatever the plate is made of, the dash stands in the same place on the same outline.
            for style in plates() {
                let cfg = AppConfig {
                    oem_dash_style: style,
                    ..fitted()
                };
                let other = place(theme, &cfg, own);
                assert_eq!((other.layout, other.behind), (placed.layout, placed.behind), "{theme}");
                let drawn = style.or_own(own_cover(theme, &cfg));
                assert_eq!(
                    other.seat,
                    placed.seat.filter(|_| drawn.is_carbon()),
                    "{theme} on {style}"
                );
            }
        }
    }

    /// An Alpine A110's plate, as the app learned it: too small for most dashes at a size that reads.
    fn alpine() -> AppConfig {
        let body = GaugeShape::round_rect(1339.0, 1700.0, 2501.0, 2091.0, 16.0);
        on_carbon(Stencil::from_shapes(&[body]))
    }

    /// A measured car ([`MEASURED_CARS`]) as the calibration fits it: the plate its rev counter gives.
    fn calibrated(car: usize) -> AppConfig {
        let (name, dials, recess) = MEASURED_CARS[car];
        let plate = Stencil::from_shapes(&dials[..1]).binnacle_fill(fill_half(name), recess);
        on_carbon(plate.expect("a round dial"))
    }

    #[test]
    fn who_goes_in_where_is_what_the_spec_says() {
        // The table of docs/design/SCRIM_FIT.md, 2c, in its order: Alpine, Subaru, Skyline, 992, GT-R.
        // It is about the full layouts; where one stays out, a compact one goes in if there is one.
        const SPEC: [(ClusterTheme, [bool; 5]); 13] = [
            (ClusterTheme::AmgMbuxSuperscreen, [true, true, true, true, false]),
            (ClusterTheme::AmgMbuxSupersport, [true, false, true, false, false]),
            (ClusterTheme::BoschDdu, [true; 5]),
            (ClusterTheme::BugattiTourbillon, [true, true, false, true, false]),
            (ClusterTheme::CarplayIsland, [true, true, true, false, false]),
            (ClusterTheme::Gt7CockpitPro, [false; 5]),
            (ClusterTheme::KoenigseggGyro, [true; 5]),
            (ClusterTheme::LiquidGlass, [false; 5]),
            (ClusterTheme::PorscheAnalog, [false; 5]),
            (ClusterTheme::RetroCyber, [false; 5]),
            (ClusterTheme::TeslaAdas, [false; 5]),
            (ClusterTheme::ValkyrieLmp1, [true, true, true, true, false]),
            (ClusterTheme::VisionSpatialGlass, [true, true, true, true, false]),
        ];
        let mut wrong = Vec::new();
        for (theme, goes_in) in SPEC {
            for (car, spec) in [3, 2, 4, 1, 0].into_iter().zip(goes_in) {
                let (name, cfg) = (MEASURED_CARS[car].0, calibrated(car));
                let own = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, (3840, 2160));
                let mut any_size = row(theme, &cfg).expect("a row");
                let at = place_row(&any_size, &cfg, own).layout;
                let fits = at != own && !at.compact;
                any_size.face.least_scale = 0.0;
                let size = place_row(&any_size, &cfg, own).layout.scale;
                let stands = match (fits, at.compact) {
                    (true, _) => String::from("in"),
                    (false, true) => format!("-, its compact layout at {:.3}", at.scale),
                    (false, false) => String::from("-"),
                };
                println!("{theme} in {name}: {size:.3} {stands}");
                if fits != spec || (!fits && any_size.compact.is_some() && !at.compact) {
                    wrong.push(format!("{theme} in {name}: {size:.3} {stands}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// Points all over what `seat` stands on (local units), each with how far it lies in from the
    /// edge.
    fn on_stand(seat: &Seat, marks: (f32, f32, f32, f32)) -> Vec<(Vec2, f32)> {
        const STEP: f32 = 8.0;
        if let Stand::Case(Shape::Polygon { points }) = seat.stand {
            return points.iter().map(|q| (*q, 0.0)).collect();
        }
        let depth = |q: Vec2| match seat.stand {
            Stand::Case(Shape::Blob { pieces, smooth }) => -blob_distance(pieces, smooth, q),
            Stand::Case(other) => panic!("a case of another kind: {other:?}"),
            Stand::Pane(_) | Stand::Dials(_) => -seat.glass_distance(q).expect("glass"),
        };
        let (x0, y0) = (marks.0 - 48.0, marks.1 - 48.0);
        let (nx, ny) = ((marks.2 + 48.0 - x0) / STEP, (marks.3 + 48.0 - y0) / STEP);
        (0..=ny as usize)
            .flat_map(|j| (0..=nx as usize).map(move |i| vec2(x0 + STEP * i as f32, y0 + STEP * j as f32)))
            .map(|q| (q, depth(q)))
            .filter(|(_, depth)| *depth >= 0.0)
            .collect()
    }

    #[test]
    fn nothing_a_dash_lights_ever_stands_on_bare_carbon() {
        let tokens = Tokens::default();
        for cfg in [fitted(), alpine(), calibrated(3), on_carbon(Stencil::EMPTY)] {
            for target in [(3840, 2160), (1920, 1080), (5120, 2160)] {
                let own = Layout::from_config(&cfg, &tokens, View::Cockpit, target);
                let to_4k = |p: Vec2| {
                    let k = target.1 as f32 / 2160.0;
                    ((p.x - 0.5 * target.0 as f32) / k + 1920.0, p.y / k)
                };
                for theme in ROWS {
                    let placed = place(theme, &cfg, own);
                    assert!(placed.on_plate() && placed.seat.is_some(), "{theme} stands on nothing");
                    assert_eq!(placed.void_cap(theme), 0.0, "{theme} hides the pool");
                    // The plate shows all round the glass or the case, on which all of it stands
                    // (`the_marks_and_the_glass_hold_everything_a_dash_lights`).
                    let plate = plate(&placed, &cfg);
                    let face = row(theme, &cfg).expect("a row").face;
                    let stand = on_stand(&placed.seat.expect("a seat"), face.marks);
                    assert!(stand.len() >= 42, "{theme}: {} points", stand.len());
                    let scale = placed.layout.scale * 2160.0 / target.1 as f32;
                    let carbon = if placed.layout == own {
                        CARBON_ROUND_PX
                    } else {
                        CARBON_PX
                    };
                    for (q, depth) in stand {
                        let at = to_4k(placed.layout.to_target(q));
                        let round = -plate.distance(at.0, at.1) - depth * scale;
                        assert!(round > carbon - 0.1, "{theme}: {round} px of plate past {q:?}");
                    }
                }
            }
        }
        // Too large for the opening, or in a car with no fit, it keeps its own size and place.
        let own = Layout::from_config(&alpine(), &tokens, View::Cockpit, (3840, 2160));
        let layout = |theme, cfg: &AppConfig| place(theme, cfg, own).layout;
        assert_ne!(layout(ClusterTheme::BoschDdu, &alpine()), own);
        assert_eq!(layout(ClusterTheme::LiquidGlass, &alpine()), own);
        for theme in ROWS {
            assert_eq!(layout(theme, &AppConfig::default()), own, "{theme}");
        }
    }

    #[test]
    fn a_plates_fasteners_stand_clear_of_the_dash_and_of_its_edge() {
        let tokens = Tokens::default();
        let learned = (0..MEASURED_CARS.len()).map(|car| (MEASURED_CARS[car].0, calibrated(car).oem_gauge_shapes));
        for (car, stencil) in learned.chain([("a car with no fit", Stencil::EMPTY)]) {
            let cfg = on_carbon(stencil);
            let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
            for theme in ROWS {
                let placed = place(theme, &cfg, own);
                let (seat, plate) = (placed.seat.expect("a seat"), plate(&placed, &cfg));
                let (pieces, n) = plate_pieces(&plate);
                let to_local = placed.layout.transform().inverse().expect("a size");
                let dash = |q: Vec2| seat.distance(to_local.apply(q)) / seat.px;
                let places = fastener_centres(&pieces[..n], plate_fuse(&plate), dash);
                for (i, (c, shown)) in places.into_iter().enumerate() {
                    assert_eq!(shown, places[i ^ 1].1, "{theme} in {car}: one of a pair");
                    let edge = -blob_distance(&pieces[..n], plate_fuse(&plate), c);
                    let room = dash(c).min(edge) - 0.5 * FASTENER;
                    assert!(
                        shown == 0.0 || room > FASTENER_CLEAR - 0.05,
                        "{theme} in {car}: {room} px at {c:?}"
                    );
                    // A plate that grows round a dash has the room for all four.
                    assert!(
                        shown == 1.0 || placed.layout != own,
                        "{theme} in {car}: no fastener at {c:?}, {room} px"
                    );
                }
            }
        }
    }

    #[test]
    fn a_dash_with_no_row_gets_glass_as_large_as_its_envelope_and_a_head_up_one_none() {
        let own = Layout::from_config(&alpine(), &Tokens::default(), View::Cockpit, (3840, 2160));
        let no_row = ClusterTheme::Gt7HoodPro;
        assert!(row(no_row, &alpine()).is_none());
        let placed = place(no_row, &alpine(), own);
        assert_eq!(placed.layout, own);
        assert_eq!(placed.seat.map(|seat| seat.stand), Some(Stand::Pane(own.envelope)));
        // It floats on the driver's sightline, over a plate that covers the dials as ever.
        let floating = place(ClusterTheme::WindshieldHud, &alpine(), own);
        assert_eq!(
            Placed {
                cover: None,
                ..floating
            },
            Placed::at(own)
        );
    }

    #[test]
    fn a_dash_brings_its_own_cover_until_the_driver_picks_one() {
        // The list of docs/design/SCRIM_FIT.md, 2c.
        const BLACK: [ClusterTheme; 9] = [
            ClusterTheme::AmgMbuxSuperscreen,
            ClusterTheme::AmgMbuxSupersport,
            ClusterTheme::Gt7CockpitPro,
            ClusterTheme::KoenigseggGyro,
            ClusterTheme::LiquidGlass,
            ClusterTheme::TeslaAdas,
            ClusterTheme::ValkyrieLmp1,
            ClusterTheme::VisionSpatialGlass,
            ClusterTheme::WindshieldHud,
        ];
        let tokens = Tokens::default();
        let cars = [fitted(), alpine(), calibrated(0), on_carbon(Stencil::EMPTY)];
        let head_up = ClusterTheme::WindshieldHud;
        for theme in ROWS.into_iter().chain([head_up]) {
            for (car, strength) in cars.iter().flat_map(|car| [100, 60].map(|s| (car, s))) {
                for style in ScrimStyle::ALL {
                    let mut cfg = AppConfig {
                        oem_dash_style: style,
                        oem_dash_opaque_pct: strength,
                        ..car.clone()
                    };
                    let want = match style {
                        ScrimStyle::ClusterOwn if BLACK.contains(&theme) => ScrimStyle::BlackOled,
                        ScrimStyle::ClusterOwn => ScrimStyle::CarbonFrosted,
                        picked => picked,
                    };
                    // The driver's row Outside frame changes the dash, not its cover.
                    let switches = matches!(
                        theme,
                        ClusterTheme::AmgMbuxSupersport | ClusterTheme::BugattiTourbillon | ClusterTheme::ValkyrieLmp1
                    );
                    for housed in [false, true].into_iter().skip(usize::from(!switches)) {
                        if switches {
                            housing::set(&mut cfg, theme, housed);
                        }
                        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
                        let placed = place(theme, &cfg, own);
                        let fit = placed.scrim(ScrimFit::from_config(&cfg, FitView::Cockpit));
                        let thin = strength < 100;
                        let drawn = if thin && want.is_plate() {
                            ScrimStyle::SoftShadow
                        } else {
                            want
                        };
                        assert_eq!(fit.style, drawn, "{theme}, {style} at {strength}%");
                        // A solid black plate is the dash's ground already.
                        let grounded = match want {
                            ScrimStyle::Off => false,
                            ScrimStyle::Dome => true,
                            plate => thin || plate.is_carbon(),
                        };
                        let stands = grounded && theme != head_up;
                        assert_eq!(placed.seat.is_some(), stands, "{theme}, {style} at {strength}%");
                    }
                }
            }
        }
        // A dash nobody has given a row yet is glass as large as its envelope.
        let no_row = ClusterTheme::Gt7HoodPro;
        assert_eq!(own_cover(no_row, &AppConfig::default()), ScrimStyle::BlackOled);
    }

    #[test]
    fn the_compact_layout_goes_in_only_where_the_full_one_cannot_be_read() {
        let tokens = Tokens::default();
        // The compact box, on glass, for a dash that reads only at its own size.
        let compact = pane(rect(-600.0, -270.0, 600.0, 270.0), 0.43);
        let row = pane(rect(-696.0, -364.0, 697.0, 226.0), OWN_SIZE).or_compact(compact);
        let narrow = |width: f32| {
            let body = GaugeShape::round_rect(1920.0 - 0.5 * width, 1400.0, 1920.0 + 0.5 * width, 1600.0, 16.0);
            on_carbon(Stencil::from_shapes(&[body]))
        };
        for (cfg, set_in, is_compact) in [
            (fitted(), true, false),
            (alpine(), true, true),
            (narrow(608.0), true, true),
            (narrow(480.0), false, false),
        ] {
            let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
            assert!(!own.compact);
            let placed = place_row(&row, &cfg, own);
            assert_eq!(placed.layout != own, set_in);
            assert_eq!(placed.layout.compact, is_compact);
            // It stands on the glass of the layout that is drawn.
            let marks = if is_compact { compact.face.marks } else { row.face.marks };
            let Some(Seat {
                stand: Stand::Pane(glass),
                ..
            }) = placed.seat
            else {
                panic!("no pane: {:?}", placed.seat);
            };
            assert_eq!((glass.min.x, glass.min.y, glass.max.x, glass.max.y), marks);
        }
    }

    #[test]
    fn no_cover_and_the_other_views_leave_the_dash_alone() {
        let tokens = Tokens::default();
        let off = AppConfig {
            oem_dash_style: ScrimStyle::Off,
            ..fitted()
        };
        let none = AppConfig {
            oem_dash_opaque_pct: 0,
            ..fitted()
        };
        for (cfg, view) in [
            (off, View::Cockpit),
            (none, View::Cockpit),
            (fitted(), View::Hood),
            (fitted(), View::Chase),
        ] {
            let own = Layout::from_config(&cfg, &tokens, view, (3840, 2160));
            let placed = place(ClusterTheme::LiquidGlass, &cfg, own);
            assert_eq!(Placed { cover: None, ..placed }, Placed::at(own), "{view:?}");
            let fit = ScrimFit::from_config(&cfg, FitView::Cockpit);
            assert_eq!(placed.scrim(fit), fit);
            assert!(!placed.on_plate());
            assert_eq!(placed.void_cap(ClusterTheme::LiquidGlass), 1.0);
            assert_eq!(placed.void_cap(ClusterTheme::RetroCyber), 0.5);
        }
    }

    /// `cfg` with the cover `style` at `strength` percent.
    fn covered(style: ScrimStyle, strength: i32, cfg: AppConfig) -> AppConfig {
        AppConfig {
            oem_dash_style: style,
            oem_dash_opaque_pct: strength,
            ..cfg
        }
    }

    #[test]
    fn over_a_dimmed_display_every_dash_keeps_its_place_and_its_ground() {
        let tokens = Tokens::default();
        let covers = ScrimStyle::ALL.into_iter().filter(|style| *style != ScrimStyle::Off);
        for (style, strength) in covers.flat_map(|style| [1, 40, 70, 99].map(|strength| (style, strength))) {
            for cfg in [
                covered(style, strength, fitted()),
                covered(style, strength, AppConfig::default()),
            ] {
                let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
                for theme in ROWS {
                    let placed = place(theme, &cfg, own);
                    let stand = row(theme, &cfg).unwrap().stand;
                    assert_eq!(placed.layout, own, "{theme:?} {style:?} {strength}%");
                    assert_eq!(
                        placed.seat,
                        Some(Seat::new(stand, &own)),
                        "{theme:?} {style:?} {strength}%"
                    );
                }
                // A dash with no row could light any part of its envelope.
                let unknown = place(ClusterTheme::MclarenSlimDisplay, &cfg, own);
                assert_eq!(unknown.seat, Some(Seat::new(Stand::Pane(own.envelope), &own)));
                // A head-up dash floats above the display.
                assert_eq!(place(ClusterTheme::WindshieldHud, &cfg, own).seat, None);
            }
        }
    }

    #[test]
    fn a_dimmed_display_is_plain_black_and_nothing_on_it_can_be_read() {
        let tokens = Tokens::default();
        for style in ScrimStyle::ALL.into_iter().filter(|style| style.is_plate()) {
            let mut before = 0.0;
            for strength in [1, 40, 70, 99] {
                let cfg = covered(style, strength, fitted());
                let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
                let fit = ScrimFit::from_config(&cfg, FitView::Cockpit);
                let scrim = place(ClusterTheme::LiquidGlass, &cfg, own).scrim(fit);
                assert_eq!(scrim.style, ScrimStyle::SoftShadow, "{style:?} {strength}%");
                assert_eq!(scrim.stencil, fit.stencil, "it stays on the car's display");
                assert!(
                    scrim.opacity >= DIM_LEAST && scrim.opacity < 1.0,
                    "{style:?} {strength}%"
                );
                assert!(scrim.opacity > before, "a stronger setting is darker");
                before = scrim.opacity;
                // Under a head-up dash how dark it is stays the driver's own choice.
                let hud = place(ClusterTheme::WindshieldHud, &cfg, own).scrim(fit);
                assert_eq!((hud.style, hud.opacity), (ScrimStyle::SoftShadow, fit.opacity));
            }
        }
        // The dome is black already, and stays the shape the driver picked.
        let cfg = covered(ScrimStyle::Dome, 70, fitted());
        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
        let dome = place(ClusterTheme::LiquidGlass, &cfg, own).scrim(ScrimFit::from_config(&cfg, FitView::Cockpit));
        assert_eq!(dome.style, ScrimStyle::Dome);
        assert!(dome.opacity >= DIM_LEAST);
    }

    #[test]
    fn a_bare_dash_stands_on_nothing_over_a_dimmed_display_only() {
        let tokens = Tokens::default();
        let marks = rect(-600.0, -300.0, 600.0, 200.0);
        let bare = pane(marks, OWN_SIZE).bare_when_dimmed();
        let cfg = covered(ScrimStyle::CarbonFrosted, 70, fitted());
        let own = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840, 2160));
        assert_eq!(place_dimmed(&bare, ScrimStyle::CarbonFrosted, own).seat, None);
        assert!(place_dimmed(&pane(marks, OWN_SIZE), ScrimStyle::CarbonFrosted, own)
            .seat
            .is_some());
        let solid = covered(ScrimStyle::CarbonFrosted, 100, fitted());
        assert!(place_row(&bare, &solid, own).seat.is_some(), "never on bare carbon");
    }

    #[test]
    fn tourbillon_without_its_frame_keeps_three_opaque_seats_over_a_dimmed_car() {
        let theme = ClusterTheme::BugattiTourbillon;
        let mut cfg = covered(ScrimStyle::CarbonFrosted, 73, fitted());
        housing::set(&mut cfg, theme, false);
        let own = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, (3840, 2160));
        let placed = place(theme, &cfg, own);
        assert_eq!(placed.layout, own);
        assert_eq!(placed.seat, Some(Seat::new(Stand::Dials(&BUGATTI_DIALS), &own)));
    }

    #[test]
    fn a_housing_the_driver_turns_on_or_off_changes_the_row() {
        let mut cfg = fitted();
        assert!(!row(ClusterTheme::AmgMbuxSupersport, &cfg).unwrap().face.own_case);
        housing::set(&mut cfg, ClusterTheme::AmgMbuxSupersport, true);
        let slab = row(ClusterTheme::AmgMbuxSupersport, &cfg).unwrap().face;
        assert!(slab.own_case && slab.marks == (SLAB.min.x, SLAB.min.y, SLAB.max.x, SLAB.max.y));
        for theme in [ClusterTheme::BugattiTourbillon, ClusterTheme::ValkyrieLmp1] {
            let housed = row(theme, &cfg).unwrap().face;
            housing::set(&mut cfg, theme, false);
            let bare = row(theme, &cfg).unwrap().face;
            assert!(housed.own_case && !bare.own_case, "{theme}");
            assert_eq!(housed.marks, bare.marks, "{theme} moves when its housing goes");
        }
    }
}
