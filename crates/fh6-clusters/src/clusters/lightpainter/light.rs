//! How bright each place of the road comes out on the film in this frame, and in what colour.
//!
//! A place is the light the lamps left there ([`Shot`]), the distance driven since ([`Fall`]) and
//! how it lies to the lens. Colours are linear and 1 is the brightest white. Every number is the
//! board's (R3.3), measured on the benchmark photo where one exists.
use super::shots::Shot;
use super::trail::{CAP, STEP};
use fh6_kit::math::finite_or;

/// Share of the light of a road that was driven away from the lens (photo: 2.6 to 3.4 times darker
/// than the leg beside it).
const AWAY: f32 = 0.195;
/// Brightest lit road, far away and at the car; the same for the lamp lines.
const ROAD_PEAK: [f32; 2] = [0.68, 0.80];
const LAMP_PEAK: [f32; 2] = [0.72, 0.95];
/// The road that takes the shift colour (m), its luminance, and the stops it gains.
const SHIFT_RUN: f32 = 120.0;
const SHIFT_PEAK: f32 = 0.92;
const SHIFT_STOPS: f32 = 0.8;
/// What the limiter leaves of the lit road.
const LIMITER: f32 = 0.60;
/// Share of the light that falls on a stone's lit face, on its end, and on its top edge.
const FACE: f32 = 0.60;
const END: f32 = 2.4 * FACE;
const EDGE: f32 = 0.494;
/// How far ahead (m) the beam meets the outer stones of a bend.
const REACH: f32 = 26.0;
/// Share of the head lamps' light that the tail lamps show in a slide.
const TAIL: f32 = 0.42;
/// The lamp cells' lowest exposure: out.
pub const LOW: f32 = -9.0;
/// The benchmark photo's own colour response on its lit road: luminance, green and blue to red.
const PHOTO: [[f32; 3]; 11] = [
    [0.0, 0.43, 0.11],
    [0.06, 0.44, 0.10],
    [0.135, 0.43, 0.09],
    [0.20, 0.44, 0.12],
    [0.29, 0.49, 0.16],
    [0.40, 0.51, 0.18],
    [0.52, 0.56, 0.22],
    [0.68, 0.67, 0.29],
    [0.82, 0.81, 0.43],
    [0.935, 0.95, 0.76],
    [1.0, 1.0, 0.96],
];

/// Relative luminance of a linear colour (Rec. 709).
fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// Lamp light of display luminance `y`, as the photo records it.
fn lamplight(y: f32) -> [f32; 3] {
    let i = PHOTO.iter().skip(1).take(9).filter(|p| p[0] < y).count();
    let (a, b) = (PHOTO[i], PHOTO[i + 1]);
    let k = ((y - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let c = [1.0, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
    c.map(|v| v * y / luminance(c))
}

/// What the stop lamps add on the film: each channel fills by itself, red first.
fn stop_light(strength: f32) -> [f32; 3] {
    [1.7, 0.150, 0.045].map(|k: f32| 1.0 - (-k * strength).exp())
}

/// What the distance behind the car does to the light.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Behind {
    /// Stops: the newest leg burns to cream, and the light dies away with the distance.
    pub stops: f32,
    /// How much of the film is left: it runs out over the oldest 290 m.
    pub cover: f32,
    /// Surfaces dissolve at the car; its lamps do not.
    pub near: f32,
    /// How much of the light a road driven away from the lens gets back beside the car.
    pub lift: f32,
    /// Display luminance of the brightest lit road.
    pub peak: f32,
    /// The same for the lamp lines.
    pub lamp: f32,
    /// How far the shift colour has run back along the newest 120 m.
    pub shift: f32,
}

/// [`Behind`] for every metre of film.
#[derive(Debug, Clone, PartialEq)]
pub struct Fall(Box<[Behind]>);

impl Default for Fall {
    fn default() -> Self {
        Self::new()
    }
}

impl Fall {
    /// Entries a metre.
    const DENSE: f32 = 1.0;
    /// All the film there is (m).
    const LENGTH: f32 = CAP as f32 * STEP;

    /// Works the table out.
    #[must_use]
    pub fn new() -> Self {
        let last = (Self::LENGTH * Self::DENSE) as usize;
        Self((0..=last).map(|i| behind(i as f32 / Self::DENSE)).collect())
    }

    /// The place `back` metres behind the car.
    #[must_use]
    pub fn at(&self, back: f32) -> Behind {
        let at = back.clamp(0.0, Self::LENGTH).max(0.0) * Self::DENSE;
        let (i, k) = (at as usize, at.fract());
        let last = self.0.len() - 1;
        let (a, b) = (self.0[i.min(last)], self.0[(i + 1).min(last)]);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Behind {
            stops: mix(a.stops, b.stops),
            cover: mix(a.cover, b.cover),
            near: mix(a.near, b.near),
            lift: mix(a.lift, b.lift),
            peak: mix(a.peak, b.peak),
            lamp: mix(a.lamp, b.lamp),
            shift: mix(a.shift, b.shift),
        }
    }
}

fn behind(back: f32) -> Behind {
    let age = back / Fall::LENGTH;
    let bell = |metres: f32| (-(back / metres).powi(2)).exp();
    let falls =
        |from: [f32; 2], metres: f32, power: f32| from[0] + (from[1] - from[0]) * (-(back / metres).powf(power)).exp();
    Behind {
        stops: 0.45 * bell(190.0) - 1.75 * age.powf(1.1),
        cover: ((1.0 - age) / 0.14).clamp(0.0, 1.0),
        near: ((back - 0.5) / 15.0).clamp(0.0, 1.0).powf(1.3),
        lift: 0.55 * bell(60.0),
        peak: falls(ROAD_PEAK, 150.0, 1.3),
        lamp: falls(LAMP_PEAK, 260.0, 1.2),
        shift: (1.0 - back / SHIFT_RUN).clamp(0.0, 1.0).powf(0.7),
    }
}

/// What the whole frame shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// How much of the shift look is on, 0..=1.
    pub shift: f32,
    /// On the limiter the lit road falls to 60 %.
    pub limiter: bool,
    /// The shift colour as light, any strength.
    pub colour: [f32; 3],
}

/// A side of the road, as the car drove it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The driver's left.
    Left,
    /// The driver's right.
    Right,
}

/// The lamp lines of one axle: the exposure (stops) of each picture of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamps {
    /// Head lamps, seen as they come.
    pub white: f32,
    /// Their core at the shift.
    pub hot: f32,
    /// Position lamps, seen from behind.
    pub ember: f32,
    /// Stop lamps.
    pub stop: f32,
    /// The glow the shift colour tints.
    pub glow: f32,
}

impl Lamps {
    /// Every lamp is out.
    pub const OUT: Self = Self {
        white: LOW,
        hot: LOW,
        ember: LOW,
        stop: LOW,
        glow: LOW,
    };
}

/// One place of the road in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Exposure of the road (stops): where its light is read in the atlas.
    pub tone: f32,
    /// Exposure of the lamps themselves.
    pub lamp: f32,
    /// Cover of the surface, 0..=1.
    pub cover: f32,
    /// How much of the light is there: it runs out before the cover does.
    pub seen: f32,
    /// How much the head lamps look into the lens, 0..=1.
    pub toward: f32,
    /// How far the two axles' trails have parted, 0..=1.
    pub slide: f32,
    /// How far the shift colour has taken over, 0..=1.
    pub shift: f32,
    /// Strength of the stop lamps' light on the road.
    pub red: f32,
    /// The same under the tail of a sliding car.
    pub rear: f32,
    /// Display luminance of the brightest lit road here.
    pub peak: f32,
    /// Cover of the lamp lines, which stay when the surfaces are gone, 0..=1.
    pub film: f32,
    /// Display luminance of the brightest lamp line here.
    pub line: f32,
    /// Light on a surface that faces the lamps, as the film takes it, shift and direction in.
    open: f32,
    /// The same without the shift, straight at the lens: what falls on the hillside.
    plain: f32,
    /// A narrow road's stones stand closer to the lamps.
    close: f32,
    /// The lamps' light by itself.
    light: f32,
    /// How far ahead of the beam the road bends, + to the left.
    turn: f32,
    /// Stop light on what stands beside the road.
    glow: f32,
    /// How much of the stop lamps shows.
    brake: f32,
    /// What is left of a surface's colour where the film runs out.
    left: f32,
    /// The shift colour at its brightest.
    colour: [f32; 3],
    /// What the limiter leaves of it.
    dim: f32,
}

impl Place {
    /// No road and no light.
    pub const NONE: Self = Self {
        tone: LOW,
        lamp: LOW,
        cover: 0.0,
        seen: 0.0,
        toward: 0.0,
        slide: 0.0,
        shift: 0.0,
        red: 0.0,
        rear: 0.0,
        peak: 0.0,
        film: 0.0,
        line: 0.0,
        light: 0.0,
        open: 0.0,
        plain: 0.0,
        close: 1.0,
        turn: 0.0,
        glow: 0.0,
        brake: 0.0,
        left: 0.0,
        colour: [0.0; 3],
        dim: 1.0,
    };

    /// The light at `shot`, `behind` the car. `facing` is the cosine between the way the car drove
    /// and the way to the lens, `shows` how much of the place the frame shows.
    #[must_use]
    pub fn new(shot: &Shot, behind: &Behind, facing: f32, shows: f32, look: &Look) -> Self {
        let share = |v: f32| finite_or(v, 0.0).clamp(0.0, 1.0);
        let stops = finite_or(shot.stops, 0.0).clamp(-4.0, 4.0) + behind.stops;
        let stops = stops + if look.limiter { LIMITER.log2() } else { 0.0 };
        let toward = 1.0 / (1.0 + (-9.0 * (finite_or(facing, 0.0).clamp(-1.0, 1.0) + 0.30)).exp());
        let way = AWAY + (1.0 - AWAY) * toward;
        let way = way + (1.0 - way) * behind.lift;
        let film = behind.cover * share(shows);
        let seen = film * behind.near;
        let shift = share(look.shift) * behind.shift;
        // Where nothing is seen the light is read at the dark end of its cells.
        let dark = seen.max(1.0 / 512.0);
        let (light, gain) = (stops.exp2(), (SHIFT_STOPS * shift).exp2());
        let (brake, glow) = (share(shot.brake), share(shot.glow));
        let bright = luminance(look.colour.map(|v| finite_or(v, 0.0).clamp(0.0, 1.0))).max(1e-3);
        Self {
            tone: stops + (way * gain * dark).log2(),
            lamp: stops + film.max(1.0 / 64.0).log2(),
            cover: (seen / 0.06).min(1.0),
            seen,
            toward,
            slide: (0.5 * finite_or(shot.split, 0.0).abs()).min(1.0),
            shift,
            red: glow * dark * light.max(0.45),
            rear: brake * dark * light,
            peak: behind.peak,
            film: (film / 0.06).min(1.0),
            line: behind.lamp,
            light,
            open: light * gain * way,
            plain: light * way,
            close: (4.0 / finite_or(shot.half, 4.0).clamp(2.2, 20.0)).powf(0.7),
            turn: finite_or(shot.bend, 0.0).clamp(-1.0, 1.0) * REACH,
            glow: glow * light * gain,
            brake,
            left: seen.powf(1.2),
            colour: look
                .colour
                .map(|v| finite_or(v, 0.0).clamp(0.0, 1.0) * SHIFT_PEAK / bright),
            dim: if look.limiter { LIMITER } else { 1.0 },
        }
    }

    /// The lit face of a guard stone. In a bend the beam goes straight on: into the outer stones,
    /// past the inner ones.
    #[must_use]
    pub fn stone(&self, side: Side) -> [f32; 3] {
        let out = match side {
            Side::Left => -self.turn,
            Side::Right => self.turn,
        };
        let meets = (1.0 + 3.6 * out.clamp(0.0, 1.6)) * (1.0 - 0.55 * (-out).clamp(0.0, 1.0));
        self.on_film(FACE * self.close * meets, 0.55, 0.75)
    }

    /// What a guard stone shows of its other faces: its top edge catches the light.
    #[must_use]
    pub fn stone_away(&self) -> [f32; 3] {
        self.on_film(EDGE, 0.0, 0.75)
    }

    /// The end of a guard stone, which meets the lamps head on.
    #[must_use]
    pub fn stone_end(&self) -> [f32; 3] {
        self.on_film(END * self.close, 1.2, 0.9)
    }

    /// The colour of a surface that takes `share` of the lamps' light, `red` of the stop lamps' and
    /// `shift` of the shift colour.
    fn on_film(&self, share: f32, red: f32, shift: f32) -> [f32; 3] {
        let y = self.peak * (1.0 - (-(share * self.open).powf(1.3)).exp());
        let (lit, stop) = (lamplight(y), stop_light(red * self.glow));
        let dim = shift * self.shift * self.dim;
        std::array::from_fn(|i| {
            let c = lit[i] + stop[i] * (1.0 - lit[i].min(1.0));
            (c * (1.0 - self.shift) + self.colour[i] * dim) * self.left
        })
    }

    /// What is left of a surface's colour here: it runs out before the surface does.
    #[must_use]
    pub fn lasts(&self) -> f32 {
        self.left
    }

    /// The lamps' light by itself, 1 at most.
    #[must_use]
    pub fn open_light(&self) -> f32 {
        self.light.min(1.0)
    }

    /// The shift colour as light on the road, and as the glow of a lamp line.
    #[must_use]
    pub fn shift_colour(&self) -> [f32; 3] {
        self.colour
    }

    /// See [`Place::shift_colour`]: its strongest channel is 1.
    #[must_use]
    pub fn shift_hue(&self) -> [f32; 3] {
        let most = self.colour.iter().fold(1e-6_f32, |a, b| a.max(*b));
        self.colour.map(|v| v / most)
    }

    /// Cover of the hatching between the two trails of a slide.
    #[must_use]
    pub fn hatch(&self) -> f32 {
        self.seen * self.slide * (1.044 * self.light.max(0.55)).min(1.0)
    }

    /// The hillside beside the road, facing the lens.
    #[must_use]
    pub fn verge(&self) -> [f32; 3] {
        let y = 0.0328 * self.plain.powf(1.3);
        let c = lamplight(0.6 * y);
        let k = if y > 0.0 { 1.0 / 0.6 } else { 0.0 };
        [c[0] * k, 0.92 * c[1] * k, 0.80 * c[2] * k]
    }

    /// The lamp lines of the front or the rear axle.
    #[must_use]
    pub fn lamps(&self, front: bool) -> Lamps {
        let k = self.slide;
        let (ahead, stop, tail) = if front {
            (k, 0.0, 1.0)
        } else {
            (0.0, self.brake * k, 1.0 - (1.0 - TAIL) * k)
        };
        let white = self.toward * (1.0 - k) + ahead;
        let stop = self.brake * (1.0 - k) + stop;
        // Two trails share the light of one.
        let apart = if k < Self::PARTED { 1.0 } else { 0.5 * (1.0 + k) };
        let level = |share: f32| {
            if share > 1e-4 {
                (self.lamp + (apart * share).log2()).max(LOW)
            } else {
                LOW
            }
        };
        let hot = level(self.shift * (1.0 - stop));
        Lamps {
            white: level(white * (1.0 - self.shift)),
            hot,
            ember: level((1.0 - white) * (1.0 - stop) * (1.0 - self.shift) * tail),
            stop: level(stop),
            glow: hot,
        }
    }

    /// From this [`Place::slide`] on the two axles have a trail each.
    pub const PARTED: f32 = 0.02;
}

#[cfg(test)]
mod tests {
    use super::super::trail::{CAP, STEP};
    use super::*;

    /// The board's own numbers (`r3_road.py`, `r3_kit.py`), worked out by its code.
    struct Case {
        back: f32,
        shot: [f32; 6],
        facing: f32,
        shows: f32,
        shift: f32,
        limiter: bool,
        light: [f32; 10],
        faces: [[f32; 3]; 2],
        away: [f32; 3],
        end: [f32; 3],
        verge: [f32; 3],
        front: [f32; 5],
        rear: [f32; 5],
    }

    const BEHIND: [(f32, [f32; 7]); 12] = [
        (0.0, [0.45, 1.0, 0.0, 0.55, 0.8, 0.95, 1.0]),
        (1.0, [0.44959, 1.0, 0.012016, 0.54985, 0.79982, 0.94971, 0.99416]),
        (4.0, [0.44797, 1.0, 0.15079, 0.54756, 0.79893, 0.94847, 0.97655]),
        (9.0, [0.44452, 1.0, 0.47789, 0.53776, 0.79694, 0.94597, 0.94689]),
        (30.0, [0.42212, 1.0, 1.0, 0.42834, 0.78607, 0.9334, 0.8176]),
        (77.0, [0.33445, 1.0, 1.0, 0.10595, 0.75883, 0.90235, 0.48753]),
        (119.0, [0.22748, 1.0, 1.0, 0.010765, 0.73725, 0.8755, 0.035041]),
        (250.0, [-0.093431, 1.0, 1.0, 1.5868e-08, 0.6972, 0.80859, 0.0]),
        (900.0, [-0.70834, 1.0, 1.0, 0.0, 0.68, 0.72272, 0.0]),
        (1800.0, [-1.5184, 0.86496, 1.0, 0.0, 0.68, 0.72001, 0.0]),
        (2000.0, [-1.7049, 0.16741, 1.0, 0.0, 0.68, 0.72, 0.0]),
        (2048.0, [-1.75, 0.0, 1.0, 0.0, 0.68, 0.72, 0.0]),
    ];

    const CASES: [Case; 8] = [
        Case {
            back: 6.0,
            shot: [0.92206, 5.5021, -0.059845, 0.0, 0.0, 0.0],
            facing: 0.69814,
            shows: 1.0,
            shift: 1.0,
            limiter: true,
            light: [-0.4782, 0.63178, 1.0, 0.27136, 0.99987, 0.0, 0.96473, 0.0, 0.0, 0.79819],
            faces: [[0.085693, 0.074031, 0.25231], [0.082298, 0.070201, 0.24996]],
            away: [0.08501, 0.072366, 0.25103],
            end: [0.10135, 0.087585, 0.30208],
            verge: [0.10898, 0.043693, 0.0090848],
            front: [-4.1939, 0.57998, -9.0, -9.0, 0.57998],
            rear: [-4.1939, 0.57998, -9.0, -9.0, 0.57998],
        },
        Case {
            back: 25.0,
            shot: [-0.10537, 4.3991, 0.0164, 0.0, 0.0, 0.0],
            facing: 0.24361,
            shows: 1.0,
            shift: 0.0,
            limiter: false,
            light: [0.3185, 0.32316, 1.0, 1.0, 0.99255, 0.0, 0.0, 0.0, 0.0, 0.78887],
            faces: [[0.49516, 0.24071, 0.077692], [0.95857, 0.65472, 0.29046]],
            away: [0.56197, 0.27902, 0.093573],
            end: [0.95274, 0.63708, 0.2755],
            verge: [0.082321, 0.032897, 0.0069565],
            front: [0.31237, -9.0, -6.746, -9.0, -9.0],
            rear: [0.31237, -9.0, -6.746, -9.0, -9.0],
        },
        Case {
            back: 70.0,
            shot: [0.54522, 5.9027, -0.025948, 1.0, 0.77172, 0.0],
            facing: 0.18836,
            shows: 1.0,
            shift: 1.0,
            limiter: false,
            light: [
                1.3167, 0.89543, 1.0, 1.0, 0.98781, 0.0, 0.54182, 1.4355, 1.8602, 0.76278,
            ],
            faces: [[0.80767, 0.66063, 1.2964], [0.78085, 0.49555, 1.1849]],
            away: [0.74456, 0.53607, 1.2093],
            end: [0.87914, 0.73302, 1.5275],
            verge: [0.13645, 0.054894, 0.011214],
            front: [-0.24826, -9.0, -9.0, 0.89543, -9.0],
            rear: [-0.24826, -9.0, -9.0, 0.89543, -9.0],
        },
        Case {
            back: 110.0,
            shot: [0.95865, 6.1898, -0.070643, 0.4, 0.3624, 5.2],
            facing: -0.68491,
            shows: 0.8,
            shift: 1.0,
            limiter: true,
            light: [
                -1.8015, 0.15144, 1.0, 0.8, 0.030349, 1.0, 0.17562, 0.40251, 0.44427, 0.74152,
            ],
            faces: [[0.60595, 0.33657, 0.27909], [0.32411, 0.085307, 0.17763]],
            away: [0.14, 0.08394, 0.17472],
            end: [0.55997, 0.20047, 0.24163],
            verge: [0.014414, 0.0057123, 0.0012597],
            front: [-0.12718, -2.358, -9.0, -9.0, -2.358],
            rear: [-9.0, -3.095, -2.1157, -1.1705, -3.095],
        },
        Case {
            back: 200.0,
            shot: [-0.22818, 4.7097, 0.044704, 0.0, 0.0, -7.6],
            facing: 0.85337,
            shows: 1.0,
            shift: 0.0,
            limiter: false,
            light: [-0.21505, -0.21501, 1.0, 1.0, 0.99997, 1.0, 0.0, 0.0, 0.0, 0.70805],
            faces: [[0.16166, 0.07057, 0.015606], [0.95148, 0.63507, 0.27439]],
            away: [0.37087, 0.16311, 0.044281],
            end: [0.78121, 0.42503, 0.16191],
            verge: [0.051003, 0.020303, 0.004378],
            front: [-0.21501, -9.0, -9.0, -9.0, -9.0],
            rear: [-9.0, -9.0, -1.4666, -9.0, -9.0],
        },
        Case {
            back: 420.0,
            shot: [-0.10769, 5.8011, 0.063522, 0.8, 0.55293, 1.1],
            facing: -0.67266,
            shows: 1.0,
            shift: 0.0,
            limiter: false,
            light: [
                -2.5808, -0.4106, 1.0, 1.0, 0.033768, 0.55, 0.0, 0.41598, 0.60185, 0.68265,
            ],
            faces: [[0.33326, 0.040526, 0.011993], [0.61497, 0.22633, 0.068887]],
            away: [0.049275, 0.021403, 0.0052054],
            end: [0.63001, 0.12729, 0.035252],
            verge: [0.006068, 0.0024023, 0.00053243],
            front: [-1.6015, -9.0, -2.6237, -2.2523, -9.0],
            rear: [-6.8185, -9.0, -3.6766, -1.1003, -9.0],
        },
        Case {
            back: 900.0,
            shot: [0.79318, 2.8298, 0.046335, 0.0, 0.0, 0.0],
            facing: -0.83693,
            shows: 0.5,
            shift: 0.0,
            limiter: false,
            light: [-3.2273, -0.91516, 1.0, 0.5, 0.0079044, 0.0, 0.0, 0.0, 0.0, 0.68],
            faces: [[0.018419, 0.0079891, 0.0019572], [0.28509, 0.14463, 0.050554]],
            away: [0.029111, 0.01269, 0.0030296],
            end: [0.14241, 0.062094, 0.015389],
            verge: [0.0083429, 0.0033039, 0.00073124],
            front: [-7.8983, -9.0, -0.9266, -9.0, -9.0],
            rear: [-7.8983, -9.0, -0.9266, -9.0, -9.0],
        },
        Case {
            back: 1850.0,
            shot: [0.26329, 3.7133, 0.033468, 0.2, 0.19039, 0.0],
            facing: -0.35579,
            shows: 1.0,
            shift: 0.0,
            limiter: false,
            light: [
                -2.8399, -1.8357, 1.0, 0.69057, 0.37705, 0.0, 0.0, 0.059166, 0.056032, 0.68,
            ],
            faces: [[0.066982, 0.014394, 0.0037775], [0.3039, 0.13211, 0.039592]],
            away: [0.040051, 0.017444, 0.004184],
            end: [0.23037, 0.076878, 0.017102],
            verge: [0.0077734, 0.0030781, 0.0006815],
            front: [-3.2429, -9.0, -2.8404, -4.1576, -9.0],
            rear: [-3.2429, -9.0, -2.8404, -4.1576, -9.0],
        },
    ];

    /// The shift colour the numbers above were worked out with.
    const VIOLET: [f32; 3] = [0.310, 0.270, 0.986];

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 0.002 * b.abs() + 2e-4
    }

    fn all_near(a: &[f32], b: &[f32], what: &str) {
        assert!(
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b)),
            "{what}: {a:?}, the board says {b:?}"
        );
    }

    fn shot(q: [f32; 6]) -> Shot {
        let [stops, half, bend, brake, glow, split] = q;
        Shot {
            stops,
            half,
            bend,
            brake,
            glow,
            split,
        }
    }

    const CRUISE: Look = Look {
        shift: 0.0,
        limiter: false,
        colour: VIOLET,
    };

    fn place(q: [f32; 6], back: f32, facing: f32, look: &Look) -> Place {
        Place::new(&shot(q), &Fall::new().at(back), facing, 1.0, look)
    }

    /// Luminance on the display.
    fn seen(c: [f32; 3]) -> f32 {
        let c = c.map(|v| v.min(1.0));
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    /// Display luminance of the road on its centre line.
    fn road(p: &Place) -> f32 {
        p.peak * (1.0 - (-(2.559 * p.tone.exp2()).powf(1.3)).exp())
    }

    const PLAIN: [f32; 6] = [0.0, 4.0, 0.0, 0.0, 0.0, 0.0];

    #[test]
    fn the_light_falls_behind_the_car_as_on_the_board() {
        let fall = Fall::new();
        for (back, [stops, cover, close, lift, peak, lamp, shift]) in BEHIND {
            let b = fall.at(back);
            let got = [b.stops, b.cover, b.near, b.lift, b.peak, b.lamp, b.shift];
            for (got, want) in got.iter().zip([stops, cover, close, lift, peak, lamp, shift]) {
                assert!((got - want).abs() < 0.006, "{back} m: {b:?}");
            }
        }
        assert_eq!(fall.at(-3.0), fall.at(0.0), "nothing lies before the car");
        assert_eq!(fall.at(9e9), fall.at(CAP as f32 * STEP));
        assert_eq!(fall.at(f32::NAN), fall.at(0.0));
        let (mut a, mut b) = (fall.at(100.0), fall.at(100.0));
        for i in 0..400 {
            b = fall.at(100.0 + i as f32 * 0.05);
            assert!(
                (a.stops - b.stops).abs() < 1e-3 && (a.peak - b.peak).abs() < 1e-3,
                "no steps between nodes"
            );
            a = b;
        }
        assert!(a == b);
    }

    #[test]
    fn a_place_is_as_bright_as_on_the_board() {
        for c in &CASES {
            let look = Look {
                shift: c.shift,
                limiter: c.limiter,
                colour: VIOLET,
            };
            let p = Place::new(&shot(c.shot), &Fall::new().at(c.back), c.facing, c.shows, &look);
            let got = [
                p.tone, p.lamp, p.cover, p.seen, p.toward, p.slide, p.shift, p.red, p.rear, p.peak,
            ];
            let at = |what: &str| format!("{what} {} m back", c.back);
            all_near(&got, &c.light, &at("light"));
            all_near(&p.stone(Side::Left), &c.faces[0], &at("left stones"));
            all_near(&p.stone(Side::Right), &c.faces[1], &at("right stones"));
            all_near(&p.stone_away(), &c.away, &at("stones from outside"));
            all_near(&p.stone_end(), &c.end, &at("ends of stones"));
            all_near(&p.verge(), &c.verge, &at("hillside"));
            for (front, want) in [(true, c.front), (false, c.rear)] {
                let l = p.lamps(front);
                all_near(&[l.white, l.hot, l.ember, l.stop, l.glow], &want, &at("lamps"));
            }
        }
    }

    /// For each of [`CASES`]: cover and brightest line of the lamps, and the cover of the slip's
    /// hatching.
    const LINES: [[f32; 3]; 8] = [
        [1.0, 0.94752, 0.0],
        [1.0, 0.93656, 0.0],
        [1.0, 0.90698, 0.0],
        [1.0, 0.88108, 0.8],
        [1.0, 0.83085, 0.89945],
        [1.0, 0.75886, 0.43198],
        [1.0, 0.72272, 0.0],
        [1.0, 0.72001, 0.0],
    ];

    #[test]
    fn the_lamps_and_the_hatching_cover_as_much_as_on_the_board() {
        for (c, want) in CASES.iter().zip(LINES) {
            let look = Look {
                shift: c.shift,
                limiter: c.limiter,
                colour: VIOLET,
            };
            let p = Place::new(&shot(c.shot), &Fall::new().at(c.back), c.facing, c.shows, &look);
            all_near(&[p.film, p.line, p.hatch()], &want, &format!("{} m back", c.back));
        }
        // The film runs out and the frame ends: the lamps go last of all.
        let end = Fall::new().at(CAP as f32 * STEP - 5.0);
        let p = Place::new(&shot(PLAIN), &end, 0.5, 1.0, &CRUISE);
        assert!(p.film < 1.0 && p.film > 0.0 && p.film >= p.seen, "{p:?}");
    }

    #[test]
    fn a_leg_driven_away_is_at_most_half_as_bright() {
        for back in [200.0, 400.0, 700.0, 1_200.0] {
            let (to, from) = (place(PLAIN, back, 0.9, &CRUISE), place(PLAIN, back, -0.9, &CRUISE));
            assert!(
                road(&to) >= 2.0 * road(&from),
                "{back} m: {} and {}",
                road(&to),
                road(&from)
            );
            assert!(seen(to.stone(Side::Left)) >= 2.0 * seen(from.stone(Side::Left)));
        }
    }

    #[test]
    fn the_beam_goes_straight_on_into_the_outer_stones_of_a_bend() {
        for back in [80.0, 400.0] {
            let left = place([0.0, 3.0, 1.0 / 15.0, 0.0, 0.0, 0.0], back, 0.2, &CRUISE);
            let right = place([0.0, 3.0, -1.0 / 15.0, 0.0, 0.0, 0.0], back, 0.2, &CRUISE);
            assert!(
                seen(left.stone(Side::Right)) > 1.5 * seen(left.stone(Side::Left)),
                "{back} m"
            );
            assert_eq!(
                left.stone(Side::Right),
                right.stone(Side::Left),
                "the same to either hand"
            );
        }
    }

    #[test]
    fn braking_adds_red_and_never_darkens() {
        for back in [40.0, 300.0, 900.0] {
            for facing in [-0.9, 0.0, 0.9] {
                let rolls = place(PLAIN, back, facing, &CRUISE);
                let brakes = place([0.0, 4.0, 0.0, 1.0, 1.0, 0.0], back, facing, &CRUISE);
                assert!(road(&brakes) >= road(&rolls) && brakes.red > 0.4 * brakes.seen);
                for (a, b) in [
                    (rolls.stone(Side::Left), brakes.stone(Side::Left)),
                    (rolls.stone_end(), brakes.stone_end()),
                ] {
                    assert!(seen(b) >= seen(a) && b[0] > a[0], "{back} m: {a:?} and {b:?}");
                    assert!(b[2] <= 0.5 * b[1], "red burns to orange, never to pink: {b:?}");
                }
            }
        }
    }

    #[test]
    fn the_newest_road_is_the_brightest() {
        let tone = |back| place(PLAIN, back, 0.5, &CRUISE).tone;
        let mut last = tone(16.0);
        for i in 1..200 {
            let t = tone(16.0 + i as f32 * 10.0);
            assert!(t < last, "{} m", 16 + i * 10);
            last = t;
        }
    }

    #[test]
    fn a_slide_shows_head_lamps_on_one_trail_and_stop_lamps_on_the_other() {
        let p = place([0.0, 6.0, 0.0, 1.0, 1.0, 8.0], 60.0, -0.8, &CRUISE);
        let (front, rear) = (p.lamps(true), p.lamps(false));
        assert!(front.white > -2.0 && front.stop <= -9.0, "{front:?}");
        assert!(rear.stop > -2.0 && rear.white <= -9.0, "{rear:?}");
        // Off the brake the tail pair is dim amber: a third of the head lamps' light at the most.
        let p = place([0.0, 6.0, 0.0, 0.0, 0.0, 8.0], 60.0, -0.8, &CRUISE);
        let (front, rear) = (p.lamps(true), p.lamps(false));
        assert!(rear.stop <= -9.0 && rear.ember < front.white - 1.2, "{rear:?}");
    }

    #[test]
    fn the_limiter_takes_the_road_to_sixty_percent() {
        let on = Look {
            limiter: true,
            ..CRUISE
        };
        let (a, b) = (place(PLAIN, 100.0, 0.5, &CRUISE), place(PLAIN, 100.0, 0.5, &on));
        assert!(near(b.tone - a.tone, 0.6_f32.log2()) && near(b.lamp - a.lamp, 0.6_f32.log2()));
    }

    #[test]
    fn hostile_values_give_colours_that_can_be_drawn() {
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e30, 0.0];
        for v in bad {
            for w in bad {
                let look = Look {
                    shift: v,
                    limiter: true,
                    colour: [w, 0.0, 0.0],
                };
                let p = Place::new(&shot([v, w, v, w, v, w]), &Fall::new().at(w), v, w, &look);
                let l = p.lamps(false);
                let all = [
                    p.stone(Side::Left),
                    p.stone(Side::Right),
                    p.stone_away(),
                    p.stone_end(),
                    p.verge(),
                    [l.white, l.hot, l.ember],
                    [l.stop, l.glow, p.tone],
                    [p.cover, p.seen, p.peak],
                    [p.red, p.rear, p.lamp],
                ];
                assert!(
                    all.iter().flatten().all(|c| c.is_finite() && c.abs() < 100.0),
                    "{v} {w}: {all:?}"
                );
            }
        }
    }
}
