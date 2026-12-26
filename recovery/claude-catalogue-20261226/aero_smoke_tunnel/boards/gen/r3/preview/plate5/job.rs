//! Writes what the hero library would send to Blender, as two files per layout: the scene, and its shots light by light.
use crate::aero::{layout::Layout, scene};
use crate::hero::{frame::PX, part::Shape, rig::{Light, Rig}};
use serde_json::Value;
use std::fmt::Write as _;
fn val(v: &Value, o: &mut String) { match v { Value::Null => o.push_str("null"), Value::Bool(b) => { write!(o, "{b}").unwrap(); } Value::Number(n) => { write!(o, "{n}").unwrap(); } Value::String(s) => { write!(o, "{s:?}").unwrap(); } Value::Array(a) => { o.push('['); for (i, x) in a.iter().enumerate() { if i > 0 { o.push(','); } val(x, o); } o.push(']'); } Value::Object(m) => { o.push('{'); for (i, (k, x)) in m.iter().enumerate() { if i > 0 { o.push(','); } write!(o, "{k:?}:").unwrap(); val(x, o); } o.push('}'); } } }
fn list<T>(it: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String { format!("[{}]", it.into_iter().map(f).collect::<Vec<_>>().join(",")) }
fn light(l: &Light, t: [f32; 3]) -> String { let (p, e) = l.place(); format!("{{\"name\":{:?},\"loc\":[{},{},{}],\"target\":[{},{},{}],\"size\":[{},{}],\"energy\":{e},\"color\":{:?},\"strip\":{}}}", l.name, t[0] * PX + p[0], -t[1] * PX + p[1], t[2] * PX + p[2], t[0] * PX, -t[1] * PX, t[2] * PX, l.size[0] * PX, l.size[1] * PX, l.color, l.strip) }
fn rig(name: &str, r: &Rig, keep: &dyn Fn(&Light) -> bool) -> String { format!("{{\"name\":{name:?},\"exposure\":{},\"hdri\":{},\"hdri_rot\":{},\"lights\":{}}}", r.exposure, r.hdri, r.hdri_rot.to_radians(), list(r.lights.iter().filter(|l| keep(l)), |l| light(l, r.target))) }
fn frame([x, y, w, h]: [f64; 4], k: f64) -> String { format!("{{\"type\":\"ORTHO\",\"res\":[{},{}],\"centre\":[{},{}],\"ortho_scale\":{}}}", (w * k).round(), (h * k).round(), (x + w / 2.0) * f64::from(PX), -(y + h / 2.0) * f64::from(PX), w * f64::from(PX)) }
pub fn write(l: &Layout, dir: &str, close: &[(&str, [f64; 4], f64)]) {
    let blend = format!("{dir}/{}.blend", l.name); let parts = scene::parts(l, scene::Glow::Nothing); let mut mats: Vec<Value> = vec![]; let mut names: Vec<String> = vec![]; let mut o = String::new();
    for p in parts.iter().chain(&scene::parts(l, scene::Glow::Tube)).chain(&scene::parts(l, scene::Glow::Lens)) { for m in &p.mats { let mut v = m.v.clone(); let glow = v.get("kind").and_then(Value::as_str) == Some("emission"); let n = if glow { format!("{}_lit", m.name()) } else { m.name().to_string() }; if !names.contains(&n) { v.insert("name".into(), Value::String(n.clone())); names.push(n); mats.push(Value::Object(v)); } } }
    write!(o, "{{\"out\":{dir:?},\"mode\":\"build\",\"blend\":{blend:?},\"materials\":").unwrap(); val(&Value::Array(mats), &mut o); o.push_str(",\"parts\":[");
    for (i, p) in parts.iter().enumerate() { if i > 0 { o.push(','); } write!(o, "{{\"name\":{:?},\"loc\":[{},{},{}],\"rot\":{},\"mats\":{:?},", p.name, p.at[0] * PX, -p.at[1] * PX, p.z * PX, -p.rot.to_radians(), p.mats.iter().map(|m| m.name()).collect::<Vec<_>>()).unwrap();
        match &p.shape { Shape::Lathe(q) => write!(o, "\"type\":\"lathe\",\"profile\":{},\"segs\":{}}}", list(&q.points, |a| format!("[{},{},{},{}]", a.r * PX, a.z * PX, a.mat, a.sharp)), if q.extents().1 > 400.0 { 512 } else { 256 }).unwrap(),
            Shape::Extrude { outline, thick, bevel } => write!(o, "\"type\":\"extrude\",\"outline\":{},\"thick\":{},\"bevel\":{}}}", list(&outline.points, |a| format!("[{},{}]", a[0] * PX, -a[1] * PX)), thick * PX, bevel * PX).unwrap(),
            Shape::Mesh(m) => { write!(o, "\"type\":\"mesh\",\"smooth\":{},\"verts\":[", m.smooth).unwrap(); for (k, v) in m.verts.iter().enumerate() { if k > 0 { o.push(','); } write!(o, "[{:.5},{:.5},{:.5}]", v[0] * PX, -v[1] * PX, v[2] * PX).unwrap(); } write!(o, "],\"faces\":{:?},\"fmats\":{:?}}}", m.faces, m.mats).unwrap(); } } }
    o.push_str("]}"); std::fs::write(format!("{dir}/{}_scene.json", l.name), &o).unwrap(); let size = o.len();
    // one picture per light, so their balance can be set afterwards
    let groups: [(&str, &[&str]); 5] = [("top", &["top"]), ("side", &["side"]), ("key", &["key"]), ("sky", &["sky"]), ("cool", &["low", "far"])]; let mut shots = vec![];
    let lit = |k: f32, tag: &str| groups.iter().map(|(n, of)| rig(&format!("{tag}{n}"), &scene::rig(k), &|l| of.contains(&l.name))).collect::<Vec<_>>();
    let all: Vec<String> = [(-135.0, "k0_"), (-160.0, "k1_"), (-110.0, "k2_")].iter().flat_map(|(k, t)| lit(*k, t)).collect();
    shots.push(format!("{{\"out\":\"{dir}/out/{0}_plate\",\"frame\":{1},\"samples\":72,\"rigs\":[{2}]}}", l.name, frame(l.view, 2.0), all.join(",")));
    let none = rig("light", &scene::rig(-135.0), &|_| false);
    let mut glow = vec![("rev", "core")]; if names.iter().any(|n| n == "lens_lit") { glow.push(("strobe", "plug")); }
    for (n, ob) in glow { let m = if ob == "plug" { "lens_lit" } else { "core_lit" }; shots.push(format!("{{\"out\":\"{dir}/out/{0}_{n}\",\"frame\":{1},\"samples\":96,\"dark\":true,\"swap\":{{{ob:?}:{m:?}}},\"rigs\":[{none}]}}", l.name, frame(l.view, 2.0))); }
    for (n, v, k) in close { shots.push(format!("{{\"out\":\"{dir}/out/{0}_{n}\",\"frame\":{1},\"samples\":96,\"rigs\":[{2}]}}", l.name, frame(*v, *k), lit(-135.0, "k0_").join(","))); }
    let r = format!("{{\"out\":{dir:?},\"mode\":\"render\",\"blend\":{blend:?},\"materials\":[],\"parts\":[],\"shots\":[{}]}}", shots.join(",")); std::fs::write(format!("{dir}/{}_shots.json", l.name), &r).unwrap();
    eprintln!("{}: {} parts, {:.1} MB, {} shots, {} pictures, materials {names:?}", l.name, parts.len(), size as f64 / 1e6, shots.len(), all.len() + shots.len() - 1 + close.len() * 4);
}
