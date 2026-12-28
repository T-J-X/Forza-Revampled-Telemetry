//! Curvature-limited boundaries of the lensed gas. Consecutive lanes use
//! the very same edge. No independently rounded stroke ends are involved.
use super::{
    lens::{self, Disk, Image, Ring},
    r_out, HOLE, M_IDLE, M_SPAN, RS_PX, SPEC,
};
use fh6_kit::{vec2, BlendMode, Gradient, LayerOptions, Painter, Palette, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

const MAX_SCALE: f32 = RS_PX * (M_IDLE + M_SPAN);
// Reserve a little of the 0.1 px tolerance for the dense orbit grid.
const MAX_DEVIATION: f32 = 0.093 / MAX_SCALE;
const MAX_SHARE_ERROR: f32 = 0.0035;
const CHORDS: usize = 8;

#[derive(Debug, Clone, Copy, Default)]
struct Sample {
    point: Vec2,
    // 0..1 is the exposed tach arc. 1..2 closes the near band.
    s: f32,
    // Unwrapped, decreasing from the near left around the far side.
    phi: f32,
}

impl Sample {
    fn between(self, other: Self, s: f32) -> Self {
        let t = ((s - self.s) / (other.s - self.s).max(f32::EPSILON)).clamp(0., 1.);
        Self {
            point: self.point + (other.point - self.point) * t,
            s,
            phi: self.phi + (other.phi - self.phi) * t,
        }
    }
}

fn at(path: &[Sample], s: f32) -> Sample {
    let i = path.partition_point(|p| p.s < s).clamp(1, path.len() - 1);
    path[i - 1].between(path[i], s)
}

fn wrap(ring: &Ring) -> Vec<Sample> {
    let n = ring.pos.len() - 1;
    let start = ring.s[..n].iter().position(|&s| s == 0.).unwrap_or(0);
    let stop = ring.s[..n].iter().position(|&s| s == 1.).unwrap_or(0);
    let last = (start + n - stop) % n;
    let mut path = Vec::with_capacity(n + 1);
    let mut distance = 0.;
    for step in 0..=n {
        let j = (start + n - step) % n;
        let point = ring.pos[j];
        let s = if step <= last {
            ring.s[j]
        } else {
            distance += (point - ring.pos[(j + 1) % n]).length();
            distance
        };
        path.push(Sample {
            point,
            s,
            phi: (start as f32 - step as f32) * TAU / n as f32,
        });
    }
    for p in &mut path[last + 1..] {
        p.s = 1. + p.s / distance.max(f32::EPSILON);
    }
    path
}

// Test the complete arc, including the tips and inflection points. A
// midpoint-only test misses an S-shaped bend. The second bound matters on
// the inverted image, which can cover a large arc with little apparent motion.
fn fits(path: &[Sample]) -> bool {
    let a = path[0];
    let b = path[path.len() - 1];
    let ab = b.point - a.point;
    let len2 = (ab.x * ab.x + ab.y * ab.y).max(1e-15);
    path[1..path.len() - 1].iter().all(|p| {
        let v = p.point - a.point;
        let t = ((v.x * ab.x + v.y * ab.y) / len2).clamp(0., 1.);
        let off = v - ab * t;
        off.x * off.x + off.y * off.y <= MAX_DEVIATION * MAX_DEVIATION
            && (a.s >= 1. || (a.s + t * (b.s - a.s) - p.s).abs() <= MAX_SHARE_ERROR)
    })
}

#[derive(Debug)]
struct Edge {
    radius: f32,
    vertices: Vec<Sample>,
}

impl Edge {
    fn new(ring: &Ring) -> Self {
        let path = wrap(ring);
        let mut vertices = vec![path[0]];
        let mut i = 0;
        // Lock both tips of the active scale and the two poles. Grow each
        // chord until a source sample would leave the tolerance, then bisect.
        for limit in [0.5, 1., 1.5, 2.] {
            let last = path.partition_point(|p| p.s < limit).min(path.len() - 1);
            while i < last {
                let mut good = i + 1;
                let mut bad = last + 1;
                while good + 1 < bad {
                    let j = (i + 2 * (good - i)).min(last);
                    if !fits(&path[i..=j]) {
                        bad = j;
                        break;
                    }
                    good = j;
                }
                while good + 1 < bad {
                    let j = good + (bad - good) / 2;
                    if fits(&path[i..=j]) {
                        good = j;
                    } else {
                        bad = j;
                    }
                }
                vertices.push(path[good]);
                i = good;
            }
        }
        Self {
            radius: ring.r,
            vertices,
        }
    }

    fn sample(&self, s: f32) -> Sample {
        at(&self.vertices, s)
    }

    fn next_break(&self, s: f32) -> f32 {
        let i = self.vertices.partition_point(|p| p.s <= s);
        self.vertices.get(i + CHORDS - 1).map_or(2., |v| v.s)
    }
}

#[derive(Debug, Clone, Copy)]
struct Section {
    lo: f32,
    hi: f32,
}

impl Section {
    fn split(self, share: f32) -> [Option<Self>; 2] {
        let s = share.clamp(self.lo, self.hi);
        [
            (s > self.lo).then_some(Self { lo: self.lo, hi: s }),
            (s < self.hi).then_some(Self { lo: s, hi: self.hi }),
        ]
    }
}

#[derive(Debug)]
struct Lane {
    emission: Emission,
    sections: Vec<Section>,
}

impl Lane {
    fn new(a: &Edge, b: &Edge, image: Image, index: usize) -> Self {
        let mut lo = 0.;
        let mut sections = Vec::new();
        for boundary in [0.5, 1., 1.5, 2.] {
            while lo < boundary {
                let hi = a.next_break(lo).min(b.next_break(lo)).min(boundary);
                sections.push(Section { lo, hi });
                lo = hi;
            }
        }
        Self {
            sections,
            emission: Emission::new(a, b, image, index),
        }
    }
}

// Bloom is accumulated before the dark cover is drawn. Drop the fully
// occluded parts of both crossings from the light source as well. Use the
// same projected polygon as the occluder so the cut scales with the disk.
fn inside_cover(p: Vec2, cover: &[Vec2]) -> bool {
    let mut inside = false;
    let mut a = cover[cover.len() - 1];
    for &b in cover {
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * ((p.y - a.y) / (b.y - a.y)) {
            inside = !inside;
        }
        a = b;
    }
    inside
}

impl Lane {
    fn cut_behind(&mut self, a: &Edge, b: &Edge, cover: &[Vec2]) {
        let hidden = |s| inside_cover(a.sample(s).point, cover) && inside_cover(b.sample(s).point, cover);
        // The lower image crosses the near band once on either side
        // of the pole. Find a covered point, then refine both boundaries.
        for start in [0., 0.5] {
            let Some(middle) = (1..64).map(|i| start + i as f32 / 128.).find(|&s| hidden(s)) else {
                continue;
            };
            let crossing = |mut outside: f32| {
                let mut inside = middle;
                for _ in 0..18 {
                    let s = 0.5 * (inside + outside);
                    if hidden(s) {
                        inside = s;
                    } else {
                        outside = s;
                    }
                }
                inside
            };
            let lo = crossing(start);
            let hi = crossing(start + 0.5);
            self.sections = self
                .sections
                .iter()
                .flat_map(|section| [section.split(lo)[0], section.split(hi)[1]].into_iter().flatten())
                .collect();
        }
    }
}

#[derive(Debug)]
struct Surface {
    edges: Vec<Edge>,
    lanes: Vec<Lane>,
}

impl Surface {
    fn new(rings: &[Ring]) -> Self {
        let edges: Vec<_> = rings.iter().map(Edge::new).collect();
        let lanes = edges
            .windows(2)
            .enumerate()
            .map(|(i, pair)| Lane::new(&pair[0], &pair[1], rings[i].image, i))
            .collect();
        Self { edges, lanes }
    }

    fn point(&self, radius: f32, s: f32) -> Vec2 {
        let idx = self
            .edges
            .partition_point(|e| e.radius < radius)
            .clamp(1, self.edges.len() - 1);
        let a = &self.edges[idx - 1];
        let b = &self.edges[idx];
        let u = ((radius - a.radius) / (b.radius - a.radius)).clamp(0., 1.);
        let p = a.sample(s).point;
        p + (b.sample(s).point - p) * u
    }
}

#[derive(Debug)]
pub(super) struct Gas {
    top: Surface,
    underside: Surface,
    cover: Vec<Vec2>,
}

impl Gas {
    pub(super) fn build(disk: &Disk) -> Self {
        let top = Surface::new(&disk.primary);
        let inner = &top.edges[0];
        // The whole inverted image fits behind the inner nine radii.
        // The near arc of that contour stays inside even at full mass.
        let outer = &top.edges[top.edges.partition_point(|e| e.radius < 9.)];
        let near = Section { lo: 1., hi: 2. };
        let mut cover = vec![inner.sample(1.).point];
        cover.extend(inner.bends(near).iter().map(|x| x.point));
        cover.push(inner.sample(2.).point);
        cover.push(outer.sample(2.).point);
        cover.extend(outer.bends(near).iter().rev().map(|x| x.point));
        cover.push(outer.sample(1.).point);
        let mut underside = Surface::new(&disk.secondary);
        for (lane, pair) in underside.lanes.iter_mut().zip(underside.edges.windows(2)) {
            lane.cut_behind(&pair[0], &pair[1], &cover);
        }
        Self { top, underside, cover }
    }

    pub(super) fn rim(&self, mass: f32, s: f32) -> Vec2 {
        let m = mass.clamp(M_IDLE, M_IDLE + M_SPAN);
        HOLE + self.top.point(r_out(m), s.clamp(0., 1.)) * (RS_PX * m)
    }
}

/// Disk light: the lit floor and the flux curve; the hot inner edge; the rest light under the
/// 0.20 static cap; the exposure that brings the lit peak to about 1 (the plate's values).
const LIT_FLOOR: f32 = 0.35;
const FLUX_GAMMA: f32 = 0.85;
const HOT_GAIN: f32 = 0.9;
const REST_BASE: f32 = 0.10;
const REST_FLUX: f32 = 0.06;
const REST_GAIN: f32 = 0.95;
const EXPOSURE: f32 = 0.95;
const APPROACH_WHITE: f32 = 0.8;

/// Lead · Design stage 4 (a): where the light goes white the grain fades to one smooth level.
const CORE_FADE: f32 = 1.4;
const CORE_LEVEL: f32 = 0.94;

/// A small seeded hash (no state; the same disk every run).
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// The two outlines of one lane, cropped continuously at the physical
/// outer radius. Every panel shares the neighbouring panel's exact cut.
#[derive(Clone, Copy)]
struct Strip<'a> {
    a: &'a Edge,
    b: &'a Edge,
    width: f32,
}

impl Strip<'_> {
    fn outer(&self, b: Sample) -> Vec2 {
        if self.width >= 1. {
            return b.point;
        }
        let inner = self.a.sample(b.s).point;
        inner + (b.point - inner) * self.width
    }

    fn middle(&self, s: f32) -> Sample {
        let a = self.a.sample(s);
        let b = self.b.sample(s);
        let t = 0.5 * self.width;
        Sample {
            point: a.point + (b.point - a.point) * t,
            s,
            phi: a.phi + (b.phi - a.phi) * t,
        }
    }

    fn polygon(&self, sec: Section, out: &mut [Vec2; 2 * (CHORDS + 1)]) -> usize {
        let mut n = 0;
        let mut add = |pt: Vec2| {
            out[n] = pt;
            n += 1;
        };
        add(self.a.sample(sec.lo).point);
        for v in self.a.bends(sec) {
            add(v.point);
        }
        add(self.a.sample(sec.hi).point);
        add(self.outer(self.b.sample(sec.hi)));
        for &v in self.b.bends(sec).iter().rev() {
            add(self.outer(v));
        }
        add(self.outer(self.b.sample(sec.lo)));
        n
    }
}

impl Edge {
    fn bends(&self, part: Section) -> &[Sample] {
        let i = self.vertices.partition_point(|p| p.s <= part.lo);
        let j = self.vertices.partition_point(|p| p.s < part.hi);
        &self.vertices[i..j]
    }
}

/// The source has no painted texture. Radial flux and orbital velocity
/// are constant on a lane. Beaming uses the true horizontal coordinate.
#[derive(Debug, Clone, Copy)]
struct Emission {
    gravity: f32,
    orbit: f32,
    hot: f32,
    flux: f32,
    seed: f32,
    grain: f32,
    filament: f32,
    image: Image,
    r: f32,
}

impl Emission {
    fn new(a: &Edge, b: &Edge, image: Image, index: usize) -> Self {
        let r = 0.5 * (a.radius + b.radius);
        let flux = (lens::page_thorne(f64::from(r)) / lens::page_thorne(lens::FLUX_PEAK_R)).max(0.) as f32;
        let seed = 1009 * index as u32 + 7;
        let crest = match image {
            Image::Primary => ((0.15 - (b.radius - a.radius)) / 0.08).clamp(0., 1.),
            Image::Secondary => ((0.18 - (b.radius - a.radius)) / 0.1).clamp(0., 1.),
        };
        let tone = hash01(seed ^ 0x51ed);
        let inner = ((4.05 - r) / 0.62).clamp(0., 1.);
        let hot = inner * inner * (3. - 2. * inner);
        Self {
            gravity: (1. - 1.5 / r).sqrt(),
            orbit: lens::omega(f64::from(r)) as f32,
            hot,
            flux,
            seed: TAU * hash01(seed),
            grain: 0.058 + 0.060 * tone.powi(2),
            filament: crest * (0.24 + 0.84 * hash01(seed ^ 0xead).powi(2)),
            r,
            image,
        }
    }

    fn exposure(self, cut: f32, lit: bool) -> f32 {
        let fade = match self.image {
            Image::Primary => ((cut - self.r) / 0.9).clamp(0., 1.),
            Image::Secondary => {
                ((self.r - SPEC.secondary.0 as f32) / 0.5)
                    .min((SPEC.secondary.1 as f32 - self.r) / 0.9)
                    .clamp(0., 1.)
                    * 0.55
            }
        };
        let level = if lit {
            let base = LIT_FLOOR + (1. - LIT_FLOOR) * self.flux.powf(FLUX_GAMMA);
            base * (1. + HOT_GAIN * self.hot)
        } else {
            (REST_BASE + REST_FLUX * self.flux.powf(0.6)) * REST_GAIN
        };
        EXPOSURE * fade * level
    }

    fn light(self, x: f32, phase: f32, exposure: f32, lit: bool) -> (f32, f32) {
        let sin_i = (SPEC.inclination_deg as f32).to_radians().sin();
        let g_app = 0.5f32.sqrt() / (1. - lens::omega(3.) as f32 * 3.466 * sin_i);
        let g = self.gravity / (1. + self.orbit * x * sin_i);
        let beam = (g / g_app).max(0.).powf(SPEC.doppler_p as f32);
        let approach = ((g - 1.) / (g_app - 1.)).clamp(0., 1.);
        let white = if lit {
            (0.93 * self.hot + APPROACH_WHITE * approach).min(1.)
        } else {
            0.
        };
        // Two long swells per orbit, with fixed phase on both sides of
        // each shared edge. The white core has no visible lane noise.
        let swell = 1. + 0.125 * (2. * phase + self.seed).sin();
        if !lit {
            let rest = 0.14 + 1.2 * self.grain + 0.44 * self.filament;
            return (exposure * beam * rest * swell, 0.);
        }
        // Keep a fine structure in the teal gas. A smooth blend
        // suppresses it where the gas tends to white.
        let grain = (self.grain + self.filament) * swell;
        let t = (white * CORE_FADE).min(1.);
        let mix = t * t * (3. - 2. * t);
        let hot = CORE_LEVEL * (1. + 0.38 * approach);
        let level = exposure * beam * (grain + (hot - grain) * mix);
        (level.min(1.55), white)
    }
}

struct Frame<'a> {
    palette: &'a Palette,
    share: f32,
    cut: f32,
    tau: f32,
}

impl Surface {
    fn pass(&self, p: &mut Painter<'_>, frame: &Frame<'_>, lit: bool) {
        p.set_blend(BlendMode::Add);
        let mut polygon = [Vec2::ZERO; 2 * (CHORDS + 1)];
        for (lane, pair) in self.lanes.iter().zip(self.edges.windows(2)) {
            let (a, b) = (&pair[0], &pair[1]);
            if a.radius >= frame.cut {
                break;
            }
            let strip = Strip {
                a,
                b,
                width: ((frame.cut - a.radius) / (b.radius - a.radius)).min(1.),
            };
            let light = lane.emission;
            let exposure = light.exposure(frame.cut, lit);
            if exposure <= 0. {
                continue;
            }
            let phase = light.orbit * frame.tau;
            for sec in &lane.sections {
                let Some(part) = sec.split(frame.share)[usize::from(!lit)] else {
                    continue;
                };
                let n = strip.polygon(part, &mut polygon);
                let from = strip.middle(part.lo);
                let to = strip.middle(part.hi);
                let start = vec2(from.point.x, 0.);
                let end = vec2(to.point.x, 0.);
                let mut paint = Gradient::linear(start, end);
                for i in 0..8 {
                    let t = i as f32 / 7.;
                    let x = from.point.x + (to.point.x - from.point.x) * t;
                    let phi = from.phi + (to.phi - from.phi) * t;
                    let (level, white) = light.light(x, phi - phase, exposure, lit);
                    let color = frame
                        .palette
                        .primary
                        .lerp(frame.palette.roles.ink, white)
                        .intensity(level);
                    paint = paint.stop(t, color);
                }
                p.fill(&Shape::Polygon { points: &polygon[..n] }, paint);
            }
        }
    }

    fn draw(&self, p: &mut Painter<'_>, frame: &Frame<'_>) {
        p.scoped(|p| self.pass(p, frame, false));
        if frame.share > 0. {
            p.layer(LayerOptions::bloom(), |p| self.pass(p, frame, true));
        }
    }
}

impl Gas {
    pub(super) fn draw(&self, p: &mut Painter<'_>, pal: &Palette, mass: f32, share: f32, tau: f32) {
        let m = mass.clamp(M_IDLE, M_IDLE + M_SPAN);
        let scale = RS_PX * m;
        let frame = Frame {
            palette: pal,
            share: share.clamp(0., 1.),
            cut: r_out(m),
            tau,
        };
        p.scoped(|p| {
            p.translate(HOLE);
            p.scale(scale);
            self.underside.draw(p, &frame);
            p.stroke(
                &Shape::circle(Vec2::ZERO, lens::B_C as f32),
                pal.primary.lerp(pal.roles.ink, 0.5).intensity(0.30),
                Stroke::new(1.5 / scale),
            );
            // In front of both the photon ring and the inverted image.
            p.fill(&Shape::Polygon { points: &self.cover }, pal.roles.oled_black);
            self.top.draw(p, &frame);
        });
    }
}

#[cfg(test)]
// Each half of one polygon holds its end samples and at most seven internal bends.
fn half_points(edge: &Edge, part: Section) -> usize {
    let path = &edge.vertices;
    let i = path.partition_point(|p| p.s <= part.lo);
    let j = path.partition_point(|p| p.s < part.hi);
    j - i + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_light_stays_under_the_static_cap() {
        let gas = Gas::build(Disk::shared(&SPEC));
        let mut peak = 0_f32;
        for surface in [&gas.top, &gas.underside] {
            for (lane, pair) in surface.lanes.iter().zip(surface.edges.windows(2)) {
                let e = lane.emission;
                let exposure = e.exposure(r_out(M_IDLE), false);
                for v in pair.iter().flat_map(|edge| &edge.vertices) {
                    let (level, white) = e.light(v.point.x, TAU / 8. - e.seed / 2., exposure, false);
                    assert_eq!(white, 0.);
                    peak = peak.max(level * 0.70);
                }
            }
        }
        println!("stationary maximum at crest {peak:.4}");
        assert!(peak > 0. && peak <= 0.20);
    }

    #[test]
    fn filled_parts_touch_for_every_cut() {
        let gas = Gas::build(Disk::shared(&SPEC));
        let mut pts = [Vec2::ZERO; 2 * (CHORDS + 1)];
        for surface in [&gas.top, &gas.underside] {
            for (lane, pair) in surface.lanes.iter().zip(surface.edges.windows(2)) {
                for &sec in &lane.sections {
                    for width in [0.01, 0.5, 1.] {
                        let strip = Strip {
                            a: &pair[0],
                            b: &pair[1],
                            width,
                        };
                        for k in 0..=10 {
                            let cut = (sec.lo + (sec.hi - sec.lo) * k as f32 * 0.1).min(1.);
                            let [on, off] = sec.split(cut);
                            for part in [on, off].into_iter().flatten() {
                                let n = strip.polygon(part, &mut pts);
                                assert_eq!(n, half_points(strip.a, part) + half_points(strip.b, part));
                                assert!(pts[..n].iter().all(|v| v.x.is_finite() && v.y.is_finite()));
                            }
                            if let (Some(x), Some(y)) = (on, off) {
                                strip.polygon(x, &mut pts);
                                let i = half_points(strip.a, x);
                                let join = [pts[i - 1], pts[i]];
                                let n = strip.polygon(y, &mut pts);
                                assert_eq!(join, [pts[0], pts[n - 1]]);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn curved_edges_fit_and_the_rev_cut_follows_the_arc() {
        let disk = Disk::shared(&SPEC);
        let gas = Gas::build(disk);
        let mut peak = 0_f32;
        let mut peak_s = 0_f32;
        for (surface, source) in [(&gas.top, &disk.primary), (&gas.underside, &disk.secondary)] {
            for (edge, ring) in surface.edges.iter().zip(source) {
                let path = wrap(ring);
                assert!(path.windows(2).all(|p| p[1].s > p[0].s));
                for pair in edge.vertices.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    let delta = b.point - a.point;
                    let denom = (delta.x * delta.x + delta.y * delta.y).max(1e-15);
                    let range = path.partition_point(|p| p.s < a.s)..path.partition_point(|p| p.s <= b.s);
                    for p in &path[range] {
                        let v = p.point - a.point;
                        let t = ((v.x * delta.x + v.y * delta.y) / denom).clamp(0., 1.);
                        peak = peak.max((v - delta * t).length() * MAX_SCALE);
                        if p.s <= 1. {
                            peak_s = peak_s.max((p.s - a.s - (b.s - a.s) * t).abs());
                        }
                    }
                }
            }
        }
        println!("maximum sag {peak:.5} px, maximum cut error {peak_s:.6} of the scale");
        assert!(peak < 0.1 && peak_s < 0.005);
    }

    #[test]
    fn only_occulted_light_leaves_the_lower_image() {
        let gas = Gas::build(Disk::shared(&SPEC));
        let surface = &gas.underside;
        for (lane, pair) in surface.lanes.iter().zip(surface.edges.windows(2)) {
            let gaps: Vec<_> = lane.sections.windows(2).filter(|p| p[0].hi < p[1].lo).collect();
            assert_eq!(gaps.len(), 2);
            assert_eq!(lane.sections.first().unwrap().lo, 0.);
            assert_eq!(lane.sections.last().unwrap().hi, 2.);
            for gap in gaps {
                let lo = gap[0].hi;
                let hi = gap[1].lo;
                for i in 1..128 {
                    let s = lo + (hi - lo) * (i as f32 / 128.);
                    let a = pair[0].sample(s).point;
                    let b = pair[1].sample(s).point;
                    for t in [0., 0.25, 0.5, 0.75, 1.] {
                        assert!(inside_cover(a + (b - a) * t, &gas.cover), "s {s}, t {t}");
                    }
                }
            }
        }
        assert!(SPEC.secondary_radii.windows(2).all(|rs| rs[0] < rs[1]));
        assert_eq!(SPEC.secondary_radii.first(), Some(&SPEC.secondary.0));
        assert_eq!(SPEC.secondary_radii.last(), Some(&SPEC.secondary.1));
        assert_eq!(SPEC.rings.1, SPEC.secondary_radii.len());
    }

    #[test]
    fn clipped_lanes_fit_with_room_for_the_overlay() {
        let gas = Gas::build(Disk::shared(&SPEC));
        let mut points = gas.cover.len();
        let mut polygons = 0;
        for surface in [&gas.top, &gas.underside] {
            for (lane, pair) in surface.lanes.iter().zip(surface.edges.windows(2)) {
                for sec in &lane.sections {
                    let n = half_points(&pair[0], *sec) + half_points(&pair[1], *sec);
                    assert!(n <= 2 * (CHORDS + 1));
                    points += n;
                    polygons += 1;
                }
            }
            println!("cumulative {polygons} panels, {points} points");
        }
        let cuts = gas.top.lanes.len() + gas.underside.lanes.len();
        assert!(points + 4 * cuts + 256 < 12_000);
        assert_eq!(SPEC.rings.0, SPEC.primary_radii.len());
        assert!(SPEC.primary_radii.windows(2).all(|r| r[0] < r[1]));
        assert_eq!(SPEC.primary_radii.first(), Some(&SPEC.primary.0));
        assert_eq!(SPEC.primary_radii.last(), Some(&SPEC.primary.1));
        assert!(polygons + cuts < 1_900);
    }

    /// RESEARCH.md §11.4, 84° at m = 1. Local screen y increases downwards.
    /// Sample the actual contours before clipping, colour and bloom. The primary
    /// near band is centred at s = 1.5. The inverted far pole is below it at s = 0.5.
    #[test]
    fn near_band_and_bowl_match_the_cockpit_reference() {
        let gas = Gas::build(Disk::shared(&SPEC));
        let inner = gas.top.point(SPEC.primary.0 as f32, 1.5);
        let outer = gas.top.point(r_out(1.0), 1.5);
        let bowl = gas.underside.point(SPEC.secondary.1 as f32, 0.5);
        for (name, point, y) in [
            ("near inner", inner, 14.0),
            ("near outer", outer, 50.0),
            ("bowl", bowl, 180.0),
        ] {
            let px = point * RS_PX;
            assert!(
                px.x.abs() <= 0.25 && (px.y - y).abs() <= 1.0,
                "{name} at {px:?}, expected (0, {y}) px"
            );
        }
    }

    #[test]
    fn visible_rim_interpolates_up_to_the_real_arch() {
        let gas = Gas::build(Disk::shared(&SPEC));
        for (m, h) in [(1., 260.), (1.15, 278.)] {
            let p = gas.rim(m, 0.5) - HOLE;
            println!("m={m} interpolated arch {p:?}");
            assert!(p.x.abs() < 0.25 && (p.y + h).abs() < 2.);
        }
        for i in 0..=100 {
            let s = i as f32 / 100.;
            let mut prev = gas.rim(M_IDLE, s);
            for j in 1..=250 {
                let next = gas.rim(M_IDLE + 0.001 * j as f32, s);
                assert!((next - prev).length() < 1., "s={s}, m step {j}");
                prev = next;
            }
        }
    }
}
