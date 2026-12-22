//! Ribbons ([`crate::Painter::ribbon`]): strips of an image laid along a path, such as a road, a
//! light trail or a wall seen in perspective.
//!
//! A ribbon is a row of cross-sections. The GPU gets the cross-sections only (64 bytes each) and
//! draws one quad from each to the next, so neighbours meet in the very same two corners: no seam,
//! and no pixel drawn twice.
use crate::color::Color;
use crate::math::{note_repair, Affine, Rect, Vec2};
use bytemuck::{Pod, Zeroable};
use std::ops::RangeInclusive;

/// How far (target pixels) the shader moves each end outwards for the soft edge
/// (`ribbon.wgsl` `WIDEN`). Half a pixel square to the side is enough; two along the
/// cross-section still reach it where the strip runs at 15 degrees to its cross-sections.
const WIDEN_PX: f32 = 2.0;
/// Ends further than this from the target's origin (pixels) are not drawn: a node just in front
/// of the eye. An `f32` still places them to a hundredth of a pixel.
const MAX_PX: f32 = 65_536.0;
/// The distances from the eye that are drawn; nearer is in it or behind it.
const DEPTHS: RangeInclusive<f32> = 1e-6..=1e6;

/// One cross-section of a ribbon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonNode {
    /// Its two ends, in local units.
    pub ends: [Vec2; 2],
    /// How far each end is from the eye, in any unit; the image is foreshortened by it. The same
    /// number everywhere for a flat strip.
    pub depth: [f32; 2],
    /// What each end reads, in 0..1 texture coordinates.
    pub uv: [Vec2; 2],
    /// Multiplied with the texel (premultiplied): colour with an alpha of 0 adds light.
    pub tint: Color,
}

/// A cross-section as the GPU sees it (`ribbon.wgsl` `Node`). 64 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct GpuNode {
    /// The two ends in target pixels.
    pub ends: [f32; 4],
    /// The texture coordinates of the two ends.
    pub uv: [f32; 4],
    /// Linear premultiplied, the opacity included.
    pub tint: [f32; 4],
    /// The distance of the two ends from the eye.
    pub depth: [f32; 2],
    /// Clip index | flags ([`node_flag`]) << 16, packed bloom.
    pub ids: [u32; 2],
}

/// Flags of a [`GpuNode`] (must match `ribbon.wgsl`).
pub(crate) mod node_flag {
    /// Nothing is drawn from this node to the one after it.
    pub const LAST: u32 = 1;
    /// The image's texels are straight alpha.
    pub const STRAIGHT: u32 = 2;
}

/// What every node of one ribbon has in common.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Strip {
    pub xf: Affine,
    pub opacity: f32,
    pub clip: u32,
    pub bloom: u32,
    pub straight: bool,
}

/// Appends `nodes` to `out`, at most `cap` in all, and returns the target pixels they reach and
/// whether some found no room. A node that cannot be drawn ends the strip, and the next one that
/// can starts another; a node without a neighbour draws nothing and is left out.
pub(crate) fn record(
    out: &mut Vec<GpuNode>,
    cap: usize,
    strip: &Strip,
    nodes: impl Iterator<Item = RibbonNode>,
) -> (Rect, bool) {
    let mut bounds = Rect::EMPTY;
    let mut dropped = false;
    let mut start = out.len();
    for node in nodes {
        match encode(strip, &node) {
            Some(_) if out.len() >= cap => {
                dropped = true;
                break;
            }
            Some(n) => out.push(n),
            None => {
                bounds = bounds.union(&end_strip(out, start));
                start = out.len();
            }
        }
    }
    bounds = bounds.union(&end_strip(out, start));
    (bounds, dropped)
}

/// Marks the last node of the strip that starts at `start`, or takes out a lonely one, and returns
/// the target pixels the strip reaches.
fn end_strip(out: &mut Vec<GpuNode>, start: usize) -> Rect {
    if out.len() == start + 1 {
        out.pop();
    }
    let strip = out.get_mut(start..).unwrap_or_default();
    let Some(last) = strip.last_mut() else {
        return Rect::EMPTY;
    };
    last.ids[0] |= node_flag::LAST << 16;
    strip
        .iter()
        .map(|n| {
            let [ax, ay, bx, by] = n.ends;
            Rect::from_points(Vec2 { x: ax, y: ay }, Vec2 { x: bx, y: by })
        })
        .fold(Rect::EMPTY, |all, n| all.union(&n))
        .expand(WIDEN_PX)
}

/// `node` for the GPU, or `None` when it cannot be drawn.
fn encode(strip: &Strip, node: &RibbonNode) -> Option<GpuNode> {
    let [a, b] = node.ends.map(|p| strip.xf.apply(p));
    let [ua, ub] = node.uv;
    let c = node.tint;
    let k = strip.opacity;
    let gpu = GpuNode {
        ends: [a.x, a.y, b.x, b.y],
        uv: [ua.x, ua.y, ub.x, ub.y],
        tint: [c.r * k, c.g * k, c.b * k, c.a * k],
        depth: node.depth,
        ids: [
            strip.clip | (u32::from(strip.straight) * node_flag::STRAIGHT) << 16,
            strip.bloom,
        ],
    };
    let known = [gpu.ends, gpu.uv, gpu.tint]
        .iter()
        .flatten()
        .chain(&gpu.depth)
        .all(|v| v.is_finite());
    if !known {
        note_repair();
        return None;
    }
    let drawn = gpu.ends.iter().all(|v| v.abs() <= MAX_PX) && gpu.depth.iter().all(|d| DEPTHS.contains(d));
    drawn.then_some(gpu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::vec2;

    /// A cross-section at `x`, 20 units high.
    fn node(x: f32) -> RibbonNode {
        RibbonNode {
            ends: [vec2(x, -10.0), vec2(x, 10.0)],
            depth: [1.0, 2.0],
            uv: [vec2(x * 0.01, 0.0), vec2(x * 0.01, 1.0)],
            tint: Color::linear(1.0, 0.5, 0.25, 1.0),
        }
    }

    fn strip() -> Strip {
        Strip {
            xf: Affine::IDENTITY,
            opacity: 1.0,
            clip: 3,
            bloom: 7,
            straight: false,
        }
    }

    /// Which of the recorded nodes end a strip.
    fn lasts(out: &[GpuNode]) -> Vec<bool> {
        out.iter().map(|n| (n.ids[0] >> 16) & node_flag::LAST != 0).collect()
    }

    fn xs(out: &[GpuNode]) -> Vec<f32> {
        out.iter().map(|n| n.ends[0]).collect()
    }

    #[test]
    fn a_node_is_64_bytes() {
        assert_eq!(std::mem::size_of::<GpuNode>(), 64);
    }

    #[test]
    fn a_strip_is_recorded_in_target_pixels() {
        let mut out = Vec::new();
        let s = Strip {
            xf: Affine::scale(0.5).then(&Affine::translate(vec2(100.0, 50.0))),
            opacity: 0.5,
            ..strip()
        };
        let (bounds, dropped) = record(&mut out, 64, &s, [0.0, 40.0, 80.0].into_iter().map(node));
        assert!(!dropped);
        assert_eq!(out.len(), 3);
        assert_eq!(out[1].ends, [120.0, 45.0, 120.0, 55.0]);
        assert_eq!(out[1].depth, [1.0, 2.0]);
        let u = node(40.0).uv[0].x;
        assert_eq!(out[1].uv, [u, 0.0, u, 1.0]);
        assert_eq!(out[1].tint, [0.5, 0.25, 0.125, 0.5], "the opacity is in the tint");
        assert_eq!(out[1].ids[0] & 0xFFFF, 3, "its clip");
        assert_eq!(out[1].ids[1], 7, "its bloom");
        assert_eq!(lasts(&out), [false, false, true]);
        // The soft edge reaches less than two pixels past the outline.
        assert!(bounds.min.x <= 99.0 && bounds.min.x >= 98.0, "{bounds:?}");
        assert!(bounds.max.y >= 56.0 && bounds.max.y <= 57.0, "{bounds:?}");
    }

    #[test]
    fn a_node_that_cannot_be_drawn_cuts_the_strip_there() {
        type Spoil = fn(&mut RibbonNode);
        let spoil: [(&str, Spoil); 7] = [
            ("an end that is no number", |n| n.ends[1].y = f32::NAN),
            ("an end at infinity", |n| n.ends[0].x = f32::INFINITY),
            ("an end far off every screen", |n| n.ends[0].x = 1.0e9),
            ("behind the eye", |n| n.depth[1] = -1.0),
            ("in the eye", |n| n.depth[0] = 0.0),
            ("a texture coordinate that is no number", |n| n.uv[0].x = f32::NAN),
            ("a tint that is no number", |n| n.tint.g = f32::NAN),
        ];
        for (what, spoil) in spoil {
            let mut out = Vec::new();
            let before = crate::math::repairs();
            let nodes = (0..6).map(|i| {
                let mut n = node(i as f32 * 10.0);
                if i == 2 {
                    spoil(&mut n);
                }
                n
            });
            let (bounds, dropped) = record(&mut out, 64, &strip(), nodes);
            assert_eq!(xs(&out), [0.0, 10.0, 30.0, 40.0, 50.0], "{what}");
            assert_eq!(lasts(&out), [false, true, false, false, true], "{what}");
            assert!(bounds.min.is_finite() && bounds.max.x < 60.0, "{what}: {bounds:?}");
            assert!(!dropped, "{what}");
            // Only a number that is none is the dash's fault; the others happen on every drive.
            let no_number = what.contains("no number") || what.contains("infinity");
            assert_eq!(crate::math::repairs() - before, u64::from(no_number), "{what}");
        }
    }

    #[test]
    fn a_node_without_a_neighbour_is_left_out() {
        let mut out = Vec::new();
        let (bounds, _) = record(&mut out, 64, &strip(), std::iter::once(node(5.0)));
        assert!(out.is_empty() && bounds.is_empty());
        let gone = |x: f32| RibbonNode {
            depth: [0.0; 2],
            ..node(x)
        };
        record(
            &mut out,
            64,
            &strip(),
            [node(0.0), gone(1.0), node(2.0), node(3.0), gone(4.0), node(5.0)].into_iter(),
        );
        assert_eq!(xs(&out), [2.0, 3.0]);
        assert_eq!(lasts(&out), [false, true]);
    }

    #[test]
    fn a_full_list_keeps_what_fits() {
        let mut out = Vec::with_capacity(8);
        let nodes = |n: usize| (0..n).map(|i| node(i as f32));
        assert!(!record(&mut out, 8, &strip(), nodes(5)).1);
        assert!(record(&mut out, 8, &strip(), nodes(5)).1, "two found no room");
        assert_eq!(xs(&out), [0.0, 1.0, 2.0, 3.0, 4.0, 0.0, 1.0, 2.0]);
        assert_eq!(lasts(&out), [false, false, false, false, true, false, false, true]);
        assert!(record(&mut out, 8, &strip(), nodes(2)).1, "no room at all");
        assert_eq!((out.len(), out.capacity()), (8, 8), "and it never grows");
        // Room for one node only: a strip needs two.
        out.truncate(7);
        assert!(record(&mut out, 8, &strip(), nodes(2)).1);
        assert_eq!(out.len(), 7);
    }
}
