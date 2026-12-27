fn finite_or(x:f32,d:f32)->f32{if x.is_finite(){x}else{d}}
#[derive(Debug,Copy,Clone)]struct Vec2{x:f32,y:f32}
fn vec2(x:f32,y:f32)->Vec2{Vec2{x,y}}
pub const RIDGE_STEP_M: f32 = 5.0;
pub const RIDGE_POINTS: usize = 120;
pub const RIDGE_SHOWN: usize = 42;
pub const RIDGE_MAX_STEP_M: f32 = 3.0;
pub const RIDGE_MIN_RANGE_M: f32 = 8.0;
/// The car's own elevation, sampled every [`RIDGE_STEP_M`] driven (the ridge on the horizon,
/// labelled "own elevation" in the handover). A fixed ring: no allocation per frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElevationTrail {
    samples: [f32; RIDGE_POINTS],
    head: usize,
    len: usize,
    /// Distance at the last sample, metres.
    last_at: f32,
    packet_at: f32,
    packet_y: f32,
    car: i32,
}

impl Default for ElevationTrail {
    fn default() -> Self {
        Self {
            samples: [0.0; RIDGE_POINTS],
            head: 0,
            len: 0,
            last_at: 0.0,
            packet_at: 0.,
            packet_y: 0.,
            car: i32::MIN,
        }
    }
}

impl ElevationTrail {
    /// Carry only the distance since the last 5 m boundary. The height
    /// interpolation stays precise even after hours on the road. A new
    /// car gets its own first height, with no inherited distance.
    pub fn drive(&mut self, car: i32, elevation: f32, metres: f32) {
        let step = finite_or(metres, 0.).max(0.);
        let at = if self.car == car && self.len != 0 {
            self.packet_at + step
        } else {
            0.
        };
        self.update(car, elevation, at);
        self.packet_at -= self.last_at;
        self.last_at = 0.;
    }

    /// Insert a reading at every 5 m boundary. Carry the remainder
    /// between packets, including when one update spans several readings.
    pub fn update(&mut self, car: i32, elevation: f32, distance: f32) {
        if self.car != car {
            *self = Self { car, ..Self::default() };
        }
        if !elevation.is_finite() || !distance.is_finite() {
            return;
        }
        let travel = distance - self.packet_at;
        let period = RIDGE_POINTS as f32 * RIDGE_STEP_M;
        if self.len == 0 || travel <= -RIDGE_STEP_M || travel >= period {
            // Do not join a different lap source or a gap longer than
            // the whole history to the skyline we have just left.
            self.len = 0;
            self.head = 0;
            self.last_at = distance;
            self.push(elevation);
        } else if travel < 0. {
            // A small backwards correction is not forward distance.
            return;
        } else if travel > 0. {
            let count = (((distance - self.last_at) / RIDGE_STEP_M) as usize).min(RIDGE_POINTS);
            let origin = self.last_at;
            for i in 1..=count {
                let at = origin + i as f32 * RIDGE_STEP_M;
                let t = ((at - self.packet_at) / travel).clamp(0., 1.);
                self.push(self.packet_y * (1. - t) + elevation * t);
                self.last_at = at;
            }
        }
        self.packet_at = distance;
        self.packet_y = elevation;
    }

    fn push(&mut self, elevation: f32) {
        let y = match self.newest() {
            Some(prev) => prev + (elevation - prev).clamp(-RIDGE_MAX_STEP_M, RIDGE_MAX_STEP_M),
            None => elevation,
        };
        self.samples[self.head] = y;
        self.head = (self.head + 1) % RIDGE_POINTS;
        self.len = (self.len + 1).min(RIDGE_POINTS);
    }

    /// The newest sample.
    #[must_use]
    pub fn newest(&self) -> Option<f32> {
        (self.len > 0).then(|| self.samples[(self.head + RIDGE_POINTS - 1) % RIDGE_POINTS])
    }

    /// Sample `k` back from the newest (0 = newest), if held.
    #[must_use]
    pub fn back(&self, k: usize) -> Option<f32> {
        (k < self.len).then(|| self.samples[(self.head + RIDGE_POINTS - 1 - k) % RIDGE_POINTS])
    }

    /// Normalize the entire 120-sample trail, with newest at the right.
    /// Narrower views keep the highest point of each column. Missing
    /// history stays low rather than stretching a short drive across it.
    pub fn profile<const N: usize>(&self, out: &mut [f32; N]) {
        out.fill(0.);
        if self.len < 2 || N == 0 {
            return;
        }
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &y in &self.samples[..self.len] {
            lo = lo.min(y);
            hi = hi.max(y);
        }
        let range = (hi - lo).max(RIDGE_MIN_RANGE_M);
        for k in 0..self.len {
            let column = (RIDGE_POINTS - 1 - k) * N / RIDGE_POINTS;
            let y = self.back(k).unwrap_or(lo);
            out[column] = out[column].max(((y - lo) / range).clamp(0., 1.));
        }
    }
}


pub const PITCH: f32 = 4.;

/// Place an edge on the raster. Round halves towards the following line
/// on both sides of zero, like the board's snap function.
pub fn snap(y: f32) -> f32 {
    (finite_or(y, 0.) / PITCH + 0.5).floor() * PITCH
}


fn altitude(x: f32, lift: f32) -> f32 {
    let h = 22. + 8. * (0.03 * x).sin() + 6. * (0.052 * x).cos() + 5. * (0.004 * x).sin() + lift;
    snap(-h)
}

fn ridge<const N: usize>(trail: &ElevationTrail, edge: f32, amplitude: f32) -> [Vec2; N] {
    debug_assert_eq!(2. * edge, (N - 1) as f32 * 16.);
    let mut heights = [0.; N];
    trail.profile(&mut heights);
    std::array::from_fn(|i| {
        let x = i as f32 * 16. - edge;
        vec2(x, altitude(x, amplitude * heights[i]))
    })
}



fn emit(label:&str,t:&ElevationTrail){
    println!("{label} {} {}",t.len, t.newest().unwrap_or(0.));
    for pt in ridge::<84>(t,664.,18.){print!("{} {} ",pt.x,pt.y)}
    println!();
    for pt in ridge::<103>(t,816.,15.){print!("{} {} ",pt.x,pt.y)}
    println!();
}
fn main(){
    let mut expected=ElevationTrail::default();
    for hz in [30,60,120,144]{
        let mut trail=ElevationTrail::default();
        let mut stale=ElevationTrail::default();
        let mut nominal=ElevationTrail::default();
        for i in 0..=hz*20+1{
           let x=30.*i as f32/hz as f32;
           let height=42. + 12.*(-((x-120.)/52.).powi(2)).exp() + 6.*(-((x-415.)/66.).powi(2)).exp();
           stale.update(120,height,9800.);
           nominal.update(120,height,x);
           trail.drive(120,height,30./hz as f32);
           if hz==60 && i==hz*8+1 {emit("240m",&trail);}
           if hz==60 && i==hz*14+1 {emit("420m",&trail);}
        }
        assert_eq!(trail.len,120);
        assert_eq!(stale.len,1);
        for j in 0..120{assert!((nominal.back(j).unwrap()-trail.back(j).unwrap()).abs()<0.002);}
        if hz==30 {expected=trail;}
        else{for j in 0..120{assert!((expected.back(j).unwrap()-trail.back(j).unwrap()).abs()<0.003);}}
        if hz==60 {emit("stale",&stale);emit("600m",&trail);emit("absolute",&nominal);}
        trail.drive(124,15.,0.);
        assert_eq!(trail.len,1);
        if hz==60 {emit("reset",&trail);}
    }
}
