"""Writes the r7 parent recipe from the r6 one (scratch): python parent.py <old recipe> <new recipe>"""
import re, sys
s = open(sys.argv[1], encoding="utf-8", newline="").read().replace("\r\n", "\n")
def cut(a, b):
    global s
    i = s.index(a); j = s.index(b, i); s = s[:i]+s[j:]
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (s.count(a), a[:80]); s = s.replace(a, b)
head = s.index("use crate::comfy::Comfy;")
s = '''//! NeuralCyberSynapse bespoke assets (`assets/clusters/neural_cyber_synapse/`), set
//! `neural_cyber_synapse`.
//!
//! The dash's asset order (RESEARCH.md §8, TASK.md): ComfyUI first, Blender last.
//!
//! - **ComfyUI:** the neuropil, a seamless 4096² greyscale plate per seed (four, so the 1:1 vet
//!   has a choice): an SDXL base, then a defocus and seamless pass in Rust. The picked one becomes
//!   the runtime haze ([`runtime_haze`]): the neighbouring cells, far out of focus behind the
//!   crown, which the dash tints and draws at 3% of the driver's colour. Depth only, never the
//!   figure.
//! - **Blender:** the nerve cell itself ([`cell`]), one lampworked glass object: its unlit plate in
//!   three light keys and the light of each part on a plate of its own.
//!
//! Everything is neutral white, so the dash tints it with the palette at runtime.
//!
//! `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set
//! neural_cyber_synapse` (hold the local GPU lock; `--only cell` or `--only neuropil` builds one
//! half). Textures and renders are cached by fingerprint, so a rebuild with nothing changed uses no
//! GPU.
'''+s[head:]
rep("use crate::hero::frame::Frame;\nuse crate::hero::mat::{self, Mat};\nuse crate::hero::part::Part;\n", "")
rep("use crate::hero::{Passes, Scene};\n", "")
rep("use std::time::Duration;\n", "use std::time::Duration;\n\nmod cell;\n")
cut("/// Image px per 4K px of every Blender render;", "/// Size of each neuropil candidate (px).")
cut("/// Bouton radius (4K px): the board's 30 px strip.", "/// The neuropil prompt: the raw material only")
i = s.index("/// The runtime haze file: the envelope's 1:1 crop of the picked plate."); j = s.index("/// A linear", i) if "/// A linear" in s[i:i+1500] else None
a = s.index("const HAZE_FEATHER: f32 = 160.0;"); a = s.index("\n", a)+1
s = s[:i]+'''/// The runtime haze file.
const HAZE_FILE: &str = "neuropil_haze.png";
/// Place of the runtime haze in the dash (local px round the anchor): left, top, width, height.
const HAZE_AT: [i32; 4] = [-600, -282, 1200, 504];
/// The whole plate shrinks to this many px, so its neighbour cells come out about a third as large
/// as the dash's own cell: far behind it. At full size its stars read as beams of light.
const HAZE_TILE: usize = 1480;
/// Row and column of the shrunk plate that land on the top-left corner of the dash's envelope
/// (-720, -320).
const HAZE_FROM: [usize; 2] = [60, 700];
/// Box-blur radius (px, three passes, about a Gaussian of 4.5 px): out of focus.
const HAZE_BLUR: usize = 4;
/// Luminance that becomes black, and the one that becomes white, in the haze.
const HAZE_LEVELS: [f32; 2] = [0.10, 0.88];
/// The middle of the oval pool the haze stays in (local px), and its radii.
const HAZE_POOL: [f32; 4] = [0.0, -30.0, 600.0, 252.0];
/// The pool is full up to this share of its radius and gone at its edge, so the haze never ends in
/// a straight line.
const HAZE_FULL: f32 = 0.18;
'''+s[a:]
# the sprites' types and builders
i = s.index("/// The unlit body's part of a [`Grade`]") if "/// The unlit body's part of a [`Grade`]" in s else s.index("#[derive(Debug, Clone, Copy, PartialEq)]\nstruct Body {")
k = s.rfind("\n\n", 0, i)+2; j = s.index("pub fn build(ctx: &mut Ctx)"); j = s.rfind("\n\n", 0, j)+2; print("dropped:\n", s[k:k+300].split("\n")[0], "...", len(s[k:j]), "bytes; next:", s[j:j+90].split("\n")[0]); s = s[:k]+s[j:]
rep('''Every file is neutral white; the dash tints it with the palette. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys.''', '''Every file is neutral white; the dash tints it with the palette and adds the light plates up. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys. \\"At\\" is the file's top-left corner in local px round the anchor, and \\"white\\" the light a full white stands for: the dash's `plates.rs` holds the same numbers.''')
i = s.index("        let row = format!("); j = s.index("        let _ = writeln!(md, \"{row}\");"); s = s[:i]+'''        let row = format!(
            "| `{HAZE_FILE}` | {}x{} | {bytes} | comfyui:sdxl base 1.0 + refiner (`{}`, seed {}) + the recipe's defocus and seamless pass, shrunk to {HAZE_TILE} px and softened, white with the light in alpha | CreativeML Open RAIL++-M | the neighbouring cells behind the crown, at 3% of the driver's colour; at ({}, {}), white = 1.30 |",
            haze.w, haze.h, pick.name, pick.seed, HAZE_AT[0], HAZE_AT[1],
        );
'''+s[j:]
rep('    if wanted(pick.name) || wanted(HAZE_FILE) {', '    if wanted("cell") || wanted(pick.name) || wanted(HAZE_FILE) {')
rep("/// Builds the neuropil candidates, then the Blender sprites, and writes the ledger.", "/// Builds the neuropil candidates, the haze and the cell, and writes the ledger.")
i = s.index("    // Blender last: the sprites, rest key then the two G-swing keys."); j = s.index("    Ok(())\n}\n", i); s = s[:i]+'''    // Blender last: the cell.
    if wanted("cell") {
        cell::build(ctx, &mut md)?;
        let _ = writeln!(
            md,
            "\\nThe neuropil candidates (`neural_cyber_synapse_neuropil_haze_a` to `_d`, ComfyUI SDXL base 1.0 + refiner, seeds 370111 to 370114, then the recipe's defocus and seamless pass, CreativeML Open RAIL++-M) are 4096 px masters; `_a` passed Tools · Asset check and Lead · Design on 2026-12-16 and is the only one shipped."
        );
        img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
        println!("  wrote {DIR}/ and its ASSETS.md");
    } else if let Some(row) = haze_row {
        // Only the haze was built: put its row into the ledger the last full build wrote.
        let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
        let old = std::fs::read_to_string(&ledger).map_err(|e| io_err(&ledger, e))?;
        img::write_file(&ledger, with_row(&old, &row, HAZE_FILE).as_bytes())?;
        println!("  updated {DIR}/ASSETS.md (haze row)");
    }
'''+s[j:]
i = s.index("/// The runtime haze: the top-left"); j = s.index("/// `ledger` with the table row for"); s = s[:i]+'''/// The runtime haze: the neighbours of the dash's cell, far behind it and out of focus. The whole
/// plate shrunk to [`HAZE_TILE`], softened, its dark floor taken to black, inside an oval pool of
/// light round the crown ([`HAZE_POOL`]). White, with the light in alpha.
fn runtime_haze(plate: &Img) -> Img {
    let n = HAZE_TILE;
    let small = plate.resize(n, n, true);
    let mut field: Vec<f32> = small.data.chunks_exact(small.c).map(|p| p[0]).collect();
    for _ in 0..3 {
        field = img::box_blur_wrap(&field, n, n, HAZE_BLUR);
    }
    let [left, top, w, h] = HAZE_AT;
    let [cx, cy, rx, ry] = HAZE_POOL;
    let [black, white] = HAZE_LEVELS;
    // The envelope's corner is (-720, -320).
    let (dx, dy) = ((left + 720) as usize, (top + 320) as usize);
    Img::from_fn(w as usize, h as usize, 4, |x, y| {
        let v = field[(y + dy + HAZE_FROM[0]) % n * n + (x + dx + HAZE_FROM[1]) % n];
        let light = ((v - black) / (white - black)).clamp(0.0, 1.0);
        let q = ((x as f32 + 0.5 + left as f32 - cx) / rx).hypot((y as f32 + 0.5 + top as f32 - cy) / ry);
        [1.0, 1.0, 1.0, light * (1.0 - img::smoothstep(HAZE_FULL, 1.0, q))]
    })
}

'''+s[j:]
# tests
for name in ("sprites_match_the_boards_sizes", "only_the_parts_that_show_unlit_are_graded", "the_grades_hold_the_static_caps_and_never_fold", "grading_keeps_hue_and_alpha", "runtime_haze_is_the_feathered_envelope_crop"):
    i = s.index("    #[test]\n    fn %s()" % name); j = s.index("\n    }\n", i)+7; s = s[:i]+s[j:].lstrip("\n")
    if not s[:i].endswith("\n\n"): s = s[:i]+"\n"+s[i:]
i = s.index("    /// The runtime files as committed, read per light key"); j = s.index("\n    }\n", i)+7
s = s[:i]+'''    /// The unlit cell as committed, read per light key (Asset check A10): over black it peaks at
    /// 0.35 at most and 95% of what shows stays at 0.20 or less, in linear light.
    #[test]
    fn the_shipped_unlit_cell_holds_the_static_caps() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(DIR);
        for key in 0..3 {
            let path = dir.join(format!("cell_rest_{key}.png"));
            let im = img::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut light: Vec<f32> = im
                .data
                .chunks_exact(4)
                .filter(|px| px[3] > 1.0 / 255.0)
                .map(|px| img::srgb_decode(px[0]) * px[3])
                .collect();
            light.sort_by(f32::total_cmp);
            let p95 = light[light.len() * 95 / 100];
            let max = light[light.len() - 1];
            assert!(max <= 0.35, "key {key}: peak {max}");
            assert!(p95 <= 0.20, "key {key}: p95 {p95}");
        }
    }

    #[test]
    fn the_haze_is_a_soft_pool_with_no_edge() {
        let plate = Img::from_fn(512, 512, 1, |x, y| {
            let v = if (x / 32 + y / 32) % 2 == 0 { 0.9 } else { 0.05 };
            [v, v, v, 1.0]
        });
        let haze = runtime_haze(&plate);
        assert_eq!([haze.w as i32, haze.h as i32, haze.c as i32], [HAZE_AT[2], HAZE_AT[3], 4]);
        for x in 0..haze.w {
            assert!(haze.get(x, 0, 3) < 0.01 && haze.get(x, haze.h - 1, 3) < 0.01);
        }
        for y in 0..haze.h {
            assert!(haze.get(0, y, 3) < 0.01 && haze.get(haze.w - 1, y, 3) < 0.01);
        }
        let light = |f: fn(f32, f32) -> f32, from: f32| haze.data.chunks_exact(4).map(|p| p[3]).fold(from, f);
        assert!(light(f32::max, 0.0) > 0.5 && light(f32::min, 1.0) >= 0.0);
        assert!(haze.data.chunks_exact(4).all(|p| p[..3] == [1.0; 3]));
        // Out of focus: no hard step between neighbours.
        let y = haze.h / 2;
        let step = (1..haze.w).map(|x| (haze.get(x, y, 3) - haze.get(x - 1, y, 3)).abs());
        assert!(step.fold(0.0, f32::max) < 0.15);
    }
'''+s[j:]
rep("\n    /// The static parts stay dimmer than the lit parts (checked when the crate compiles).\n    const _: () = assert!(STATIC_POWER < LIT_POWER);\n", "")
open(sys.argv[2], "w", encoding="utf-8", newline="\n").write(s)
