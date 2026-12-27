//! The car's figures as a font (`figures.ttf`): the sixteen outlines of [`super::print`], so that the
//! cluster can print scales that change with the car. Nothing is drawn here: each outline is written as a
//! TrueType glyph, its cubic curves as four quadratic pieces each (0.03 of a hundredth of the height off).
//!
//! 100 units of an outline are the height of a figure, 0.70 em. A glyph's width holds the space after it,
//! as [`super::print::gap`] has it for a figure of three; the 1 of a pair wants 0.07 em of tracking more.
use super::print::{gap, GLYPHS};
use crate::error::{tool_err, Result};

/// Font units to the em, and to a hundredth of a figure's height.
const EM: i32 = 2000;
const UNIT: f32 = 14.0;
/// Where the outlines' foot lies, so that the middle of the height is the middle of a figure.
const FOOT: f32 = 100.5;
/// Space before a glyph, taken off the space after it: half of what follows a 0, so that a number that
/// ends in 0 stands in the middle of its width.
const BEFORE: f32 = 8.0;
/// Pieces a curve is cut into.
const PIECES: usize = 4;

/// A point of a glyph in font units, y up, and whether the line runs through it or is only pulled by it.
type Point = (i32, i32, bool);

/// The font file.
pub fn figures() -> Result<Vec<u8>> {
    let mut chars: Vec<_> = GLYPHS.iter().collect();
    chars.sort_by_key(|g| g.0);
    let (mut glyf, mut loca, mut hmtx) = (Vec::new(), vec![0; 4], words(&[EM / 2, 0]));
    // Glyph 0 stands for what the font lacks: it draws nothing.
    let (mut most, mut widest, mut bounds) = ([0_usize; 2], EM / 2, [i32::MAX, i32::MAX, i32::MIN, i32::MIN]);
    for (c, w, x0, path) in chars.iter().copied() {
        loca.extend(long(glyf.len()));
        let lines = outline(path, *x0)?;
        let points = lines.iter().map(Vec::len).sum();
        let all = || lines.iter().flatten();
        let span = |v: fn(&Point) -> i32| (all().map(v).min().unwrap_or(0), all().map(v).max().unwrap_or(0));
        let ((l, r), (b, t)) = (span(|p| p.0), span(|p| p.1));
        glyf.extend(words(&[lines.len() as i32, l, b, r, t]));
        let mut last = -1;
        for line in &lines {
            last += line.len() as i32;
            glyf.extend(words(&[last]));
        }
        // No instructions. Then a byte for each point, and each point's step from the one before it.
        glyf.extend(words(&[0]));
        glyf.extend(all().map(|p| u8::from(p.2)));
        for axis in [|p: &Point| p.0, |p: &Point| p.1] {
            let mut from = 0;
            for v in all().map(axis) {
                glyf.extend(words(&[v - from]));
                from = v;
            }
        }
        glyf.resize(glyf.len().next_multiple_of(4), 0);
        let advance = ((w + gap(*c, 3)) * UNIT).round() as i32;
        hmtx.extend(words(&[advance, l]));
        most = [most[0].max(points), most[1].max(lines.len())];
        widest = widest.max(advance);
        bounds = [bounds[0].min(l), bounds[1].min(b), bounds[2].max(r), bounds[3].max(t)];
    }
    loca.extend(long(glyf.len()));
    let codes: Vec<i32> = chars.iter().map(|g| g.0 as i32).collect();
    let count = codes.len() as i32 + 1;
    let cap = (100.0 * UNIT) as i32;
    let [l, b, r, t] = bounds;
    let head = words(&[
        1, 0, 1, 0, 0, 0, 0x5F0F, 0x3CF5, 3, EM, 0, 0, 0, 0, 0, 0, 0, 0, l, b, r, t, 0, 8, 2, 1, 0,
    ]);
    let hhea = words(&[1, 0, t, b, 0, widest, l, 0, r, 1, 0, 0, 0, 0, 0, 0, 0, count]);
    let mut maxp = words(&[1, 0, count, most[0] as i32, most[1] as i32, 0, 0, 1]);
    maxp.resize(32, 0);
    // Weight 500, width 3 (condensed), and the height of a capital, by which the kit sets a size.
    let mut os2 = words(&[4, widest / 2, 500, 3, 0]);
    os2.resize(62, 0);
    let (first, last) = (codes.first().copied().unwrap_or(0), codes.last().copied().unwrap_or(0));
    os2.extend(words(&[
        0x40, first, last, t, b, 0, t, -b, 1, 0, 0, 0, 0, cap, 0, 32, 1,
    ]));
    let mut post = words(&[3, 0]);
    post.resize(32, 0);
    Ok(file(vec![
        (*b"OS/2", os2),
        (*b"cmap", cmap(&codes)),
        (*b"glyf", glyf),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
        (*b"loca", loca),
        (*b"maxp", maxp),
        (*b"name", names()),
        (*b"post", post),
    ]))
}

/// Whole numbers of 16 bits, as a font stores them; one below 0 as its two's complement.
fn words(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|w| (*w as u16).to_be_bytes()).collect()
}

/// A whole number of 32 bits.
fn long(v: usize) -> [u8; 4] {
    (v as u32).to_be_bytes()
}

/// The closed lines of an SVG path of M, L, C and Z: outer ones clockwise, the holes in them the other way.
fn outline(path: &str, x0: f32) -> Result<Vec<Vec<Point>>> {
    let place = |[x, y]: [f32; 2], on: bool| -> Point {
        let (x, y) = ((x - x0 + BEFORE) * UNIT, (FOOT - y) * UNIT);
        (x.round() as i32, y.round() as i32, on)
    };
    let mut lines = Vec::new();
    for text in path.split('Z').filter(|l| !l.is_empty()) {
        let (mut line, mut at, mut rest): (Vec<Point>, _, _) = (Vec::new(), [0.0; 2], text);
        while let Some(what) = rest.chars().next() {
            let end = rest[1..].find(char::is_alphabetic).map_or(rest.len(), |i| i + 1);
            let v: Vec<f32> = rest[1..end].split([' ', ',']).filter_map(|n| n.parse().ok()).collect();
            match (what, v.as_slice()) {
                ('M' | 'L', &[x, y]) => {
                    at = [x, y];
                    line.push(place(at, true));
                }
                ('C', &[ax, ay, bx, by, x, y]) => {
                    for [pull, to] in quadratics([at, [ax, ay], [bx, by], [x, y]]) {
                        line.extend([place(pull, false), place(to, true)]);
                    }
                    at = [x, y];
                }
                _ => {
                    return Err(tool_err(
                        "font",
                        format!("cannot read {what}{v:?} in a figure's outline"),
                    ))
                }
            }
            rest = &rest[end..];
        }
        line.dedup();
        if line.len() > 1 && line.first() == line.last() {
            line.pop();
        }
        lines.push(line);
    }
    let turned = |i: usize| {
        let holes = lines
            .iter()
            .enumerate()
            .filter(|(k, l)| *k != i && inside(l, lines[i][0]));
        (area(&lines[i]) > 0.0) != (holes.count() % 2 == 1)
    };
    let turn: Vec<bool> = (0..lines.len()).map(turned).collect();
    for (line, _) in lines.iter_mut().zip(turn).filter(|(_, turn)| *turn) {
        // The first point stays the first, so that a line never starts beside itself.
        line.reverse();
        line.rotate_right(1);
    }
    Ok(lines)
}

/// A cubic curve as quadratic pieces: for each the point that pulls it, and its end.
fn quadratics([a, b, c, d]: [[f32; 2]; 4]) -> [[[f32; 2]; 2]; PIECES] {
    let point = |t: f32| {
        let s = 1.0 - t;
        [0, 1].map(|i| s * s * s * a[i] + 3.0 * s * s * t * b[i] + 3.0 * s * t * t * c[i] + t * t * t * d[i])
    };
    let slope = |t: f32| {
        let s = 1.0 - t;
        [0, 1].map(|i| 3.0 * (s * s * (b[i] - a[i]) + 2.0 * s * t * (c[i] - b[i]) + t * t * (d[i] - c[i])))
    };
    let step = 1.0 / PIECES as f32;
    std::array::from_fn(|k| {
        let (t, u) = (k as f32 * step, (k + 1) as f32 * step);
        let (from, to, v, w) = (point(t), point(u), slope(t), slope(u));
        [
            [0, 1].map(|i| 0.5 * (from[i] + to[i]) + 0.25 * step * (v[i] - w[i])),
            to,
        ]
    })
}

/// Twice the area inside a line, below 0 when it runs clockwise.
fn area(line: &[Point]) -> f64 {
    let next = line.iter().cycle().skip(1);
    line.iter()
        .zip(next)
        .map(|(a, b)| f64::from(a.0) * f64::from(b.1) - f64::from(b.0) * f64::from(a.1))
        .sum()
}

/// Whether a point lies inside a line.
fn inside(line: &[Point], (x, y, _): Point) -> bool {
    let next = line.iter().cycle().skip(1);
    let crossed = line.iter().zip(next).filter(|(a, b)| {
        (a.1 > y) != (b.1 > y) && f64::from(x - a.0) < f64::from(b.0 - a.0) * f64::from(y - a.1) / f64::from(b.1 - a.1)
    });
    crossed.count() % 2 == 1
}

/// Which character is which glyph: one run for each, from glyph 1 on.
fn cmap(codes: &[i32]) -> Vec<u8> {
    let runs = codes.len() as i32 + 1;
    let log = runs.ilog2() as i32;
    let search = 2 << log;
    let ends = || codes.iter().copied().chain([0xFFFF]);
    let step = codes.iter().enumerate().map(|(i, c)| i as i32 + 1 - c).chain([1]);
    let mut v = vec![
        0,
        1,
        3,
        1,
        0,
        12,
        4,
        16 + 8 * runs,
        0,
        2 * runs,
        search,
        log,
        2 * runs - search,
    ];
    v.extend(ends());
    v.push(0);
    v.extend(ends());
    v.extend(step);
    v.extend(std::iter::repeat_n(0, codes.len() + 1));
    words(&v)
}

/// The font's names.
fn names() -> Vec<u8> {
    let list = [
        (1, "Hakosuka Dial"),
        (2, "Regular"),
        (4, "Hakosuka Dial"),
        (6, "HakosukaDial"),
    ];
    let (mut out, mut text) = (words(&[0, list.len() as i32, 6 + 12 * list.len() as i32]), Vec::new());
    for (id, name) in list {
        let wide: Vec<i32> = name.encode_utf16().map(i32::from).collect();
        out.extend(words(&[3, 1, 0x409, id, 2 * wide.len() as i32, text.len() as i32]));
        text.extend(words(&wide));
    }
    out.extend(text);
    out
}

/// The tables as one file, with the sums that a font carries.
fn file(tables: Vec<([u8; 4], Vec<u8>)>) -> Vec<u8> {
    let sum = |b: &[u8]| {
        b.chunks(4).fold(0_u32, |s, c| {
            let mut four = [0; 4];
            four[..c.len()].copy_from_slice(c);
            s.wrapping_add(u32::from_be_bytes(four))
        })
    };
    let n = tables.len();
    let log = n.ilog2();
    let search = 16_i32 << log;
    let mut out = words(&[1, 0, n as i32, search, log as i32, 16 * n as i32 - search]);
    let (mut at, mut head) = (12 + 16 * n, 0);
    for (tag, data) in &tables {
        if tag == b"head" {
            head = at;
        }
        out.extend(tag);
        out.extend(sum(data).to_be_bytes());
        out.extend(long(at));
        out.extend(long(data.len()));
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in tables {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let whole = 0xB1B0_AFBA_u32.wrapping_sub(sum(&out));
    out[head + 8..head + 12].copy_from_slice(&whole.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Area under the pen, below 0 for lines that run clockwise, and the lowest and highest y it met.
    struct Pen {
        from: [f64; 2],
        at: [f64; 2],
        area: f64,
        span: [f64; 2],
    }

    impl Default for Pen {
        fn default() -> Self {
            let span = [f64::INFINITY, f64::NEG_INFINITY];
            Self {
                from: [0.0; 2],
                at: [0.0; 2],
                area: 0.0,
                span,
            }
        }
    }

    impl Pen {
        fn to(&mut self, x: f64, y: f64) {
            self.area += 0.5 * (self.at[0] * y - x * self.at[1]);
            self.at = [x, y];
            self.span = [self.span[0].min(y), self.span[1].max(y)];
        }
    }

    impl ttf_parser::OutlineBuilder for Pen {
        fn move_to(&mut self, x: f32, y: f32) {
            self.from = [f64::from(x), f64::from(y)];
            self.at = self.from;
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.to(f64::from(x), f64::from(y));
        }
        fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
            let (a, [bx, by], [x, y]) = (self.at, [x1, y1].map(f64::from), [x, y].map(f64::from));
            for i in 1..=32 {
                let t = f64::from(i) / 32.0;
                let s = 1.0 - t;
                self.to(
                    s * s * a[0] + 2.0 * s * t * bx + t * t * x,
                    s * s * a[1] + 2.0 * s * t * by + t * t * y,
                );
            }
        }
        fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
            panic!("a TrueType glyph has no cubic curves");
        }
        fn close(&mut self) {
            let [x, y] = self.from;
            self.to(x, y);
        }
    }

    /// Area of a traced outline in its own units, holes taken off, and its top and foot: worked out from
    /// the curves themselves.
    fn traced(path: &str) -> (f64, [f64; 2]) {
        let mut span = [f64::INFINITY, f64::NEG_INFINITY];
        let areas = path.split('Z').filter(|l| !l.is_empty()).map(|line| {
            let (mut pen, mut rest) = (Pen::default(), line);
            while let Some(what) = rest.chars().next() {
                let end = rest[1..].find(char::is_alphabetic).map_or(rest.len(), |i| i + 1);
                let v: Vec<f64> = rest[1..end].split([' ', ',']).map(|n| n.parse().unwrap()).collect();
                match what {
                    'M' => (pen.from, pen.at) = ([v[0], v[1]], [v[0], v[1]]),
                    'L' => pen.to(v[0], v[1]),
                    _ => {
                        let a = pen.at;
                        for i in 1..=64 {
                            let t = f64::from(i) / 64.0;
                            let s = 1.0 - t;
                            let on = |k: usize| {
                                s * s * s * a[k]
                                    + 3.0 * s * s * t * v[k]
                                    + 3.0 * s * t * t * v[2 + k]
                                    + t * t * t * v[4 + k]
                            };
                            pen.to(on(0), on(1));
                        }
                    }
                }
                rest = &rest[end..];
            }
            let [x, y] = pen.from;
            pen.to(x, y);
            span = [span[0].min(pen.span[0]), span[1].max(pen.span[1])];
            pen.area.abs()
        });
        let mut areas: Vec<f64> = areas.collect();
        areas.sort_by(|a, b| b.total_cmp(a));
        (areas[0] - areas[1..].iter().sum::<f64>(), span)
    }

    #[test]
    fn the_font_holds_the_cars_figures_with_their_widths_and_holes() {
        let bytes = figures().unwrap();
        if let Some(dir) = std::env::var_os("HAKOSUKA_SCENES") {
            std::fs::write(std::path::Path::new(&dir).join("figures.ttf"), &bytes).unwrap();
        }
        let font = ttf_parser::Face::parse(&bytes, 0).unwrap();
        assert_eq!((font.units_per_em(), font.capital_height()), (2000, Some(1400)));
        assert_eq!(font.number_of_glyphs() as usize, GLYPHS.len() + 1);
        for (c, w, _, path) in GLYPHS {
            let id = font.glyph_index(c).unwrap();
            let wide = (w + gap(c, 3)) * UNIT;
            assert!(
                (f32::from(font.glyph_hor_advance(id).unwrap()) - wide).abs() <= 0.5,
                "{c}"
            );
            let mut pen = Pen::default();
            let r = font.outline_glyph(id, &mut pen).unwrap();
            // Outer lines run clockwise and the holes against them, so the sum is the ink.
            let (ink, [top, foot]) = traced(path);
            let ink = ink * f64::from(UNIT * UNIT);
            assert!((-pen.area / ink - 1.0).abs() < 0.002, "{c}: {} of {ink}", -pen.area);
            // Each figure stands as high and as low as it was traced.
            for (is, was) in pen.span.into_iter().zip([foot, top]) {
                let was = (f64::from(FOOT) - was) * f64::from(UNIT);
                assert!((is - was).abs() < 2.0, "{c}: {is}, not {was}");
            }
            // Before a 0, which ends every number of a scale, the space is the car's, and the number
            // stands in the middle of its width: both to half a hundredth of the height (the X begins
            // that much early).
            const NEAR: f32 = 0.6 * UNIT;
            let after = wide - f32::from(r.x_max);
            assert!((after + BEFORE * UNIT - gap(c, 3) * UNIT).abs() <= NEAR, "{c}: {after}");
            assert!((f32::from(r.x_min) - BEFORE * UNIT).abs() <= NEAR, "{c}: {}", r.x_min);
            assert!(c != '0' || (after - f32::from(r.x_min)).abs() <= 1.5, "{after}");
        }
    }
}
