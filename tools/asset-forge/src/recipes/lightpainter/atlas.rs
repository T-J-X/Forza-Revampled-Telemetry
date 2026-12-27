//! One texture for many cells, packed on shelves, so that the dash draws its whole road from a
//! single image: draws batch only while the image stays the same.
use crate::img::{srgb_encode, Img};

/// Where a packed cell lies, in texels (what stands past its ends left out).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Left edge.
    pub x: usize,
    /// Top edge.
    pub y: usize,
    /// Width.
    pub w: usize,
    /// Height.
    pub h: usize,
}

/// What a cell shows a few texels past its two ends, where the filter still reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// Nothing.
    Cut,
    /// The row runs on: so many texels of its far end.
    Repeat(usize),
    /// The end value, for so many texels: an exposure or a strength runs along the cell.
    Hold(usize),
}

/// A cell waiting to be packed.
#[derive(Debug, Clone)]
struct Cell {
    name: String,
    tex: Img,
    past: usize,
    gap: usize,
}

/// One row of cells.
#[derive(Debug, Clone, Copy)]
struct Shelf {
    top: usize,
    high: usize,
    used: usize,
    gap: usize,
}

/// The cells of one texture.
#[derive(Debug, Clone)]
pub struct Atlas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

/// A packed texture: sRGB-encoded, premultiplied colour with its cover, and where each cell lies.
#[derive(Debug, Clone)]
pub struct Packed {
    /// The texture, cut to the height used.
    pub image: Img,
    /// Name and place of each cell, in packing order.
    pub slots: Vec<(String, Slot)>,
}

impl Atlas {
    /// An empty texture of `width` texels, at most `height` high.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: Vec::new(),
        }
    }

    /// Adds a cell of linear, premultiplied colour (four channels): colour beyond the cover adds
    /// light. `gap` clear texels stay above and below it.
    pub fn put(&mut self, name: &str, tex: &Img, ends: Ends, gap: usize) {
        let past = match ends {
            Ends::Cut => 0,
            Ends::Repeat(n) | Ends::Hold(n) => n.min(tex.w),
        };
        let tex = Img::from_fn(tex.w + 2 * past, tex.h, 4, |x, y| {
            let x = match ends {
                Ends::Repeat(_) => (x + tex.w - past) % tex.w,
                Ends::Cut | Ends::Hold(_) => x.saturating_sub(past).min(tex.w - 1),
            };
            [tex.get(x, y, 0), tex.get(x, y, 1), tex.get(x, y, 2), tex.get(x, y, 3)]
        });
        self.cells.push(Cell {
            name: name.to_owned(),
            tex,
            past,
            gap,
        });
    }

    /// Packs the cells, widest gap first, then tallest.
    ///
    /// # Errors
    /// The name of the first cell that does not fit.
    pub fn pack(mut self) -> Result<Packed, String> {
        self.cells.sort_by_key(|c| {
            (
                std::cmp::Reverse(c.gap),
                std::cmp::Reverse(c.tex.h),
                std::cmp::Reverse(c.tex.w),
            )
        });
        let mut image = Img::new(self.width, self.height, 4);
        let mut slots = Vec::with_capacity(self.cells.len());
        let mut shelves: Vec<Shelf> = Vec::new();
        for c in &self.cells {
            let (w, h) = (c.tex.w, c.tex.h);
            let open = shelves
                .iter()
                .position(|s| s.gap == c.gap && s.high >= h && s.used + w <= self.width);
            let i = match open {
                Some(i) => i,
                None => {
                    // The clear band between two shelves serves both of them.
                    let top = shelves.last().map_or(c.gap, |s| s.top + s.high + s.gap.max(c.gap));
                    if w > self.width || top + h + c.gap > self.height {
                        return Err(c.name.clone());
                    }
                    shelves.push(Shelf {
                        top,
                        high: h,
                        used: 0,
                        gap: c.gap,
                    });
                    shelves.len() - 1
                }
            };
            let s = &mut shelves[i];
            let (x0, y0) = (s.used, s.top);
            s.used += w + 1;
            for y in 0..h {
                for x in 0..w {
                    for ch in 0..3 {
                        image.set(x0 + x, y0 + y, ch, srgb_encode(c.tex.get(x, y, ch).clamp(0.0, 1.0)));
                    }
                    image.set(x0 + x, y0 + y, 3, c.tex.get(x, y, 3).clamp(0.0, 1.0));
                }
            }
            let slot = Slot {
                x: x0 + c.past,
                y: y0,
                w: w - 2 * c.past,
                h,
            };
            slots.push((c.name.clone(), slot));
        }
        let used = shelves.last().map_or(1, |s| s.top + s.high + s.gap);
        image.data.truncate(self.width * used * 4);
        image.h = used;
        Ok(Packed { image, slots })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: usize, h: usize, v: [f32; 4]) -> Img {
        Img::from_fn(w, h, 4, |_, _| v)
    }

    fn ramp() -> Img {
        Img::from_fn(20, 2, 4, |x, _| [x as f32 / 20.0, 0.0, 0.0, 1.0])
    }

    fn slot(p: &Packed, name: &str) -> Slot {
        p.slots
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(|| panic!("{name} is missing"), |(_, s)| *s)
    }

    #[test]
    fn a_packed_cell_reads_back_encoded_and_keeps_light_without_cover() {
        let mut a = Atlas::new(64, 64);
        a.put(
            "light",
            &Img::from_fn(5, 3, 4, |x, y| [x as f32 / 8.0, y as f32 / 4.0, 1.0, 0.0]),
            Ends::Cut,
            1,
        );
        let p = a.pack().expect("fits");
        let s = slot(&p, "light");
        assert_eq!((s.w, s.h), (5, 3));
        for y in 0..3 {
            for x in 0..5 {
                let got = |ch| p.image.get(s.x + x, s.y + y, ch);
                assert!((got(0) - srgb_encode(x as f32 / 8.0)).abs() < 1e-6);
                assert!((got(1) - srgb_encode(y as f32 / 4.0)).abs() < 1e-6);
                assert!((got(2) - 1.0).abs() < 1e-6 && got(3) == 0.0);
            }
        }
    }

    #[test]
    fn cells_keep_their_gaps_and_never_overlap() {
        let mut a = Atlas::new(100, 200);
        let sizes = [
            (60, 20, 4),
            (30, 18, 4),
            (90, 7, 4),
            (40, 30, 1),
            (40, 28, 1),
            (10, 5, 1),
            (20, 5, 1),
        ];
        for (i, &(w, h, gap)) in sizes.iter().enumerate() {
            a.put(&format!("c{i}"), &flat(w, h, [1.0; 4]), Ends::Cut, gap);
        }
        let p = a.pack().expect("fits");
        assert_eq!(p.slots.len(), sizes.len());
        let gap = |name: &str| sizes[name[1..].parse::<usize>().expect("number")].2;
        for (i, (na, a)) in p.slots.iter().enumerate() {
            assert!(
                a.x + a.w <= p.image.w && a.y >= gap(na) && a.y + a.h + gap(na) <= p.image.h,
                "{na} {a:?}"
            );
            for (nb, b) in &p.slots[i + 1..] {
                let g = gap(na).max(gap(nb));
                let apart_x = a.x + a.w < b.x || b.x + b.w < a.x;
                let apart_y = a.y + a.h + g <= b.y || b.y + b.h + g <= a.y;
                assert!(apart_x || apart_y, "{na} {a:?} touches {nb} {b:?}");
            }
        }
    }

    #[test]
    fn a_repeating_row_runs_on_past_both_ends() {
        let mut a = Atlas::new(64, 16);
        a.put("row", &ramp(), Ends::Repeat(3), 1);
        let p = a.pack().expect("fits");
        let s = slot(&p, "row");
        assert_eq!((s.w, s.h), (20, 2));
        for k in 0..3 {
            assert_eq!(p.image.get(s.x - 1 - k, s.y, 0), p.image.get(s.x + 19 - k, s.y, 0));
            assert_eq!(p.image.get(s.x + 20 + k, s.y, 0), p.image.get(s.x + k, s.y, 0));
        }
    }

    #[test]
    fn an_axis_holds_its_end_values() {
        let mut a = Atlas::new(64, 16);
        a.put("axis", &ramp(), Ends::Hold(2), 1);
        let p = a.pack().expect("fits");
        let s = slot(&p, "axis");
        assert_eq!((s.x, s.w), (2, 20));
        for k in 0..2 {
            assert_eq!(p.image.get(s.x - 1 - k, s.y, 0), p.image.get(s.x, s.y, 0));
            assert_eq!(p.image.get(s.x + 20 + k, s.y, 0), p.image.get(s.x + 19, s.y, 0));
        }
    }

    #[test]
    fn a_cell_that_does_not_fit_is_named() {
        let mut a = Atlas::new(32, 32);
        a.put("small", &flat(8, 8, [1.0; 4]), Ends::Cut, 1);
        a.put("wide", &flat(33, 2, [1.0; 4]), Ends::Cut, 1);
        assert_eq!(a.pack().err().as_deref(), Some("wide"));
        let mut a = Atlas::new(32, 32);
        a.put("first", &flat(30, 20, [1.0; 4]), Ends::Cut, 1);
        a.put("second", &flat(30, 19, [1.0; 4]), Ends::Cut, 1);
        assert_eq!(a.pack().err().as_deref(), Some("second"));
    }

    #[test]
    fn the_texture_is_cut_to_the_height_used() {
        let mut a = Atlas::new(32, 4096);
        a.put("one", &flat(8, 9, [1.0; 4]), Ends::Cut, 2);
        assert_eq!(a.pack().expect("fits").image.h, 13);
    }
}
