#[allow(dead_code, unused_imports, unused_variables)]
pub mod hero {
    #[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/frame.rs"] pub mod frame; #[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/geom.rs"] pub mod geom; #[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/mat.rs"] pub mod mat; #[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/part.rs"] pub mod part; #[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/hero/rig.rs"] pub mod rig;
    pub mod sdxl { pub struct Job { pub upscale: Option<String>, pub prefix: String } impl Job { pub fn new(_: &str, _: &str, _: u64) -> Self { Self { upscale: None, prefix: String::new() } } } pub fn build(_: &Job) -> String { String::new() } }
    use std::path::{Path, PathBuf};
    #[derive(Clone, Copy)] pub struct Passes { pub beauty: bool, pub swing: bool, pub data: bool, pub ao: bool, pub rmh: bool, pub emission: bool }
    impl Passes { pub const BEAUTY: Passes = Passes { beauty: true, swing: false, data: false, ao: false, rmh: false, emission: false }; }
    pub struct Rendered { pub beauty: Vec<PathBuf>, pub emission: Option<PathBuf> }
    pub struct Scene { pub name: String, pub frame: frame::Frame, pub rig: rig::Rig, pub swing: Vec<f32>, pub parts: Vec<part::Part>, pub samples: u32, pub passes: Passes }
    impl Scene { pub fn new(name: &str, frame: frame::Frame) -> Self { Self { name: name.into(), frame, rig: rig::Rig::hero(1.0, 0.0), swing: vec![], parts: vec![], samples: 1, passes: Passes::BEAUTY } } pub fn render(&self, _: &(), _: &Path) -> crate::error::Result<Rendered> { Ok(Rendered { beauty: vec![], emission: None }) } }
}
pub mod comfy { pub struct Comfy; impl Comfy { pub fn connect(_: &()) -> crate::error::Result<Self> { Ok(Self) } pub fn run_retry(&self, _: &str, _: std::time::Duration) -> crate::error::Result<Vec<Vec<u8>>> { Ok(vec![]) } pub fn free(&self) {} } }
pub mod ledger { pub fn fingerprint(_: &[&[u8]]) -> String { String::new() } }
pub mod paths { pub const UPSCALER: &str = "x"; }
pub mod error { #[derive(Debug)] pub struct ForgeError; pub type Result<T> = std::result::Result<T, ForgeError>; pub fn io_err(_: &std::path::Path, _: std::io::Error) -> ForgeError { ForgeError } pub fn tool_err(_: &str, _: impl Into<String>) -> ForgeError { ForgeError } }
pub mod ctx { pub struct Ctx { pub paths: () } impl Ctx { pub fn abs(&self, r: &str) -> std::path::PathBuf { r.into() } pub fn scratch(&self, r: &str) -> crate::error::Result<std::path::PathBuf> { Ok(r.into()) } } }
pub mod img {
    pub struct Img { pub w: usize, pub h: usize, pub c: usize, pub data: Vec<f32> }
    impl Img { pub fn get_clamp(&self, x: isize, y: isize, ch: usize) -> f32 { self.get(x.clamp(0, self.w as isize - 1) as usize, y.clamp(0, self.h as isize - 1) as usize, ch) } pub fn sample(&self, x: f32, y: f32, ch: usize, _: bool) -> f32 { let (fx, fy) = (x - 0.5, y - 0.5); let (x0, y0) = (fx.floor(), fy.floor()); let (tx, ty) = (fx - x0, fy - y0); let g = |i: f32, j: f32| self.get_clamp(i as isize, j as isize, ch); (g(x0, y0) * (1.0 - tx) + g(x0 + 1.0, y0) * tx) * (1.0 - ty) + (g(x0, y0 + 1.0) * (1.0 - tx) + g(x0 + 1.0, y0 + 1.0) * tx) * ty } pub fn from_fn(w: usize, h: usize, c: usize, mut f: impl FnMut(usize, usize) -> [f32; 4]) -> Self { let mut data = vec![]; for y in 0..h { for x in 0..w { data.extend_from_slice(&f(x, y)[..c]); } } Self { w, h, c, data } } pub fn get(&self, x: usize, y: usize, ch: usize) -> f32 { self.data[(y * self.w + x) * self.c + ch] } pub fn to_channels(&self, c: usize) -> Img { Img { w: self.w, h: self.h, c, data: self.data.clone() } } }
    pub fn srgb_encode(v: f32) -> f32 { let v = v.clamp(0.0, 1.0); if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } }
    pub fn srgb_decode(v: f32) -> f32 { if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
    pub fn load(_: &std::path::Path) -> crate::error::Result<Img> { Ok(Img { w: 0, h: 0, c: 4, data: vec![] }) }
    pub fn save_png(_: &Img, _: &std::path::Path, _: bool, _: bool) -> crate::error::Result<u64> { Ok(0) }
    pub fn write_file(_: &std::path::Path, _: &[u8]) -> crate::error::Result<u64> { Ok(0) }
    pub fn box_down(s: &Img, _: usize) -> Img { s.to_channels(4) }
}
