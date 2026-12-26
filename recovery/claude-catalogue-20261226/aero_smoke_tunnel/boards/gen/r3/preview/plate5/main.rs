#![allow(dead_code, unused_imports, unused_variables)]
//! Look test of the recipe's scene on the CPU. usage: look <full|compact> <x> <y> <w> <h> <scale> <spp> <out.f32> [lit]
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/"] pub mod hero { pub mod frame; pub mod geom; pub mod mat; pub mod part; pub mod rig; }
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/recipes/aero_smoke_tunnel/"] pub mod aero { pub mod solid; pub mod car; pub mod layout; pub mod mirror; pub mod scene; }
mod trace; mod job;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let n = |i: usize| a[i].parse::<f32>().unwrap();
    if a[1] == "job" { job::write(&aero::layout::full(), &a[2], &[("car", [-80.0, -135.0, 160.0, 270.0], 5.0), ("nozzle", [-60.0, -262.0, 120.0, 120.0], 7.0), ("end", [380.0, -270.0, 140.0, 300.0], 4.0)]); job::write(&aero::layout::compact(), &a[2], &[]); return; }
    if a[1] == "glaze" { // glaze <layout> <x> <y> <w> <h> <scale> <turn> <ceiling.f32> <out.f32> : what the car's glass adds, linear
        let l = if a[2] == "compact" { aero::layout::compact() } else { aero::layout::full() }; let raw = std::fs::read(&a[9]).unwrap(); let u = |i: usize| u32::from_le_bytes(raw[i..i + 4].try_into().unwrap()) as usize; let (cw, ch) = (u(0), u(4));
        let g = |x: isize, y: isize, c: usize| { let i = 8 + ((y.clamp(0, ch as isize - 1) as usize * cw + x.clamp(0, cw as isize - 1) as usize) * 4 + c) * 4; f32::from_le_bytes(raw[i..i + 4].try_into().unwrap()) };
        let look = |u: f32, v: f32, c: usize| { let (fx, fy) = (u - 0.5, v - 0.5); let (x0, y0) = (fx.floor(), fy.floor()); let (tx, ty) = (fx - x0, fy - y0); let (i, j) = (x0 as isize, y0 as isize); (g(i, j, c) * (1.0 - tx) + g(i + 1, j, c) * tx) * (1.0 - ty) + (g(i, j + 1, c) * (1.0 - tx) + g(i + 1, j + 1, c) * tx) * ty };
        let level: f32 = std::env::var("LEVEL").ok().and_then(|k| k.parse().ok()).unwrap_or(12.0);
        let k = n(7); let (nx, ny) = ((n(5) * k).round() as usize, (n(6) * k).round() as usize); let mut out = Vec::with_capacity(nx * ny * 16 + 8); out.extend((nx as u32).to_le_bytes()); out.extend((ny as u32).to_le_bytes());
        for j in 0..ny { for i in 0..nx { let mut seen = [0.0f32; 4]; for [dx, dy] in [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]] {
            let (x, y) = (f64::from(n(3)) + (i as f64 + dx) / f64::from(k), f64::from(n(4)) + (j as f64 + dy) / f64::from(k)); let (x, y) = ((x - l.car[0]) / l.car_scale, (y - l.car[1]) / l.car_scale);
            if let Some(q) = aero::mirror::glint(x, y, f64::from(n(8))) { let fold = |v: f64| { let v = v.rem_euclid(2.0); (if v > 1.0 { 2.0 - v } else { v }) as f32 }; let (u, v) = (fold(q.at[0]) * cw as f32, fold(q.at[1]) * ch as f32); for c in 0..3 { seen[c] += 0.25 * level * q.share as f32 * look(u, v, c); } } }
            for v in seen { out.extend(v.to_le_bytes()); } } }
        std::fs::write(&a[10], out).unwrap(); return; }
    let l = if a[1] == "compact" { aero::layout::compact() } else { aero::layout::full() }; let lit = a.get(9).map(String::as_str) == Some("lit");
    let t0 = std::time::Instant::now(); let window = [n(2), n(3), n(4), n(5)];
    let parts = aero::scene::parts(&l, if lit { aero::scene::Glow::Tube } else { aero::scene::Glow::Nothing }); let mut rig = aero::scene::rig(std::env::var("KEY").ok().and_then(|k| k.parse().ok()).unwrap_or(-135.0));
    if let Ok(only) = std::env::var("ONLY") { rig.lights.retain(|l| only.split(',').any(|o| o == l.name)); }
    let w = trace::World::new(&parts, &rig, &["mirror"], &["soft"], window); let t1 = t0.elapsed();
    let (nx, ny, px) = trace::render(&w, window, n(6), n(7) as u32, std::env::var("THREADS").ok().and_then(|k| k.parse().ok()).unwrap_or(5));
    let mut out = Vec::with_capacity(px.len() * 4 + 8); out.extend((nx as u32).to_le_bytes()); out.extend((ny as u32).to_le_bytes()); for v in &px { out.extend(v.to_le_bytes()); }
    std::fs::write(&a[8], out).unwrap(); eprintln!("{} triangles, {} x {}, set up {:.1?}, traced {:.1?}", w.count(), nx, ny, t1, t0.elapsed() - t1);
}
