#![allow(dead_code, unused_imports, unused_variables)]
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/"] pub mod hero { pub mod frame; pub mod geom; pub mod mat; pub mod part; pub mod rig; }
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/recipes/aero_smoke_tunnel/"] pub mod aero { pub mod solid; pub mod car; pub mod layout; pub mod scene; }
fn main() {
    use hero::part::Shape; use std::io::Write;
    let l = if std::env::args().nth(1).as_deref() == Some("compact") { aero::layout::compact() } else { aero::layout::full() };
    let mut o = std::io::BufWriter::new(std::io::stdout().lock());
    let rig = aero::scene::rig(-135.0);
    for g in &rig.lights { writeln!(o, "R {} {} {} {} {} {} {} {:?} {}", g.name, g.az, g.el, g.dist, g.size[0], g.size[1], g.power, g.color, g.strip).unwrap(); }
    writeln!(o, "X {} {} {} {:?}", rig.hdri, rig.hdri_rot, rig.exposure, rig.target).unwrap();
    for p in aero::scene::parts(&l, false) {
        writeln!(o, "P {} {}", p.name, p.mats.iter().map(|m| m.name().to_string()).collect::<Vec<_>>().join(",")).unwrap();
        for m in &p.mats { writeln!(o, "M {:?}", m.v).unwrap(); }
        match &p.shape {
            Shape::Mesh(m) => { writeln!(o, "S {}", m.smooth).unwrap(); for v in &m.verts { writeln!(o, "v {} {} {}", v[0] + p.at[0], v[1] + p.at[1], v[2] + p.z).unwrap(); } for (f, s) in m.faces.iter().zip(&m.mats) { writeln!(o, "f {} {}", s, f.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")).unwrap(); } }
            Shape::Lathe(q) => { writeln!(o, "L {} {} {}", p.at[0], p.at[1], p.z).unwrap(); for a in &q.points { writeln!(o, "l {} {} {} {}", a.r, a.z, a.mat, a.sharp as u8).unwrap(); } }
            Shape::Extrude { outline, thick, bevel } => { writeln!(o, "E {} {} {}", p.z, thick, bevel).unwrap(); for a in &outline.points { writeln!(o, "e {} {}", a[0], a[1]).unwrap(); } }
        }
    }
}
