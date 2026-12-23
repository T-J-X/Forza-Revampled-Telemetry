//! The materials of plate v2: real metal colours, one finish per neighbour (film-grade-hardware,
//! `D:\FH6\shared\pages_2026-12-21\skills\`), lit as TJX's film is and shown as that light leaves them.
use super::ply::PlyMap;
use crate::hero::mat::{self, Mat};

/// How much light the ruby holds.
const RUBY_GLOW: f32 = 0.7;
/// Grade-5 titanium, and its polished edge.
const TITANIUM: [f32; 3] = [0.62, 0.60, 0.575];
const TITANIUM_EDGE: [f32; 3] = [0.84, 0.825, 0.80];
/// The movement's steel, and its polished edge: neutral, as measured on reference 12.
const STEEL: [f32; 3] = [0.655, 0.68, 0.70];
const STEEL_EDGE: [f32; 3] = [0.85, 0.87, 0.885];
/// 5N rose gold, as measured on reference 06: the reflection itself is copper, not grey with a tint.
pub const ROSE: [f32; 3] = [0.90, 0.415, 0.205];
const ROSE_EDGE: [f32; 3] = [0.98, 0.53, 0.285];
/// The same gold where the light falls on it, as on the hands of reference 06: paler, its green .66 and its blue
/// .40 of its red. The rev hand is exposed for its light side, the batons are not.
const HAND_GOLD: [f32; 3] = [0.90, 0.56, 0.35];
pub const HAND_GOLD_EDGE: [f32; 3] = [0.98, 0.65, 0.445];

/// The rail's satin land.
pub fn rail() -> Mat {
    mat::spun(TITANIUM)
        .rough(0.36)
        .set("aniso", 0.8)
        .set("grain", 0.9)
        .set("across", true)
        .named("rail_satin")
}
/// The rail's inner slope, ground across the rail's own grain.
pub fn rail_slope() -> Mat {
    mat::sunray(TITANIUM)
        .rough(0.30)
        .set("aniso", 0.6)
        .set("grain", 0.8)
        .set("across", true)
        .named("rail_slope")
}
/// Polished titanium: every edge of the rail, the lens setting and the bar.
pub fn titanium_edge() -> Mat {
    mat::polished(TITANIUM_EDGE).rough(0.12).named("titanium_polished")
}
/// The satin top of the lens setting: blasted, so no brushing competes with the gear inside it.
pub fn setting() -> Mat {
    mat::machined_alu().color(TITANIUM).rough(0.30).named("setting_satin")
}
/// The rail's groove and the setting's rebate.
pub fn groove() -> Mat {
    mat::matte([0.012, 0.012, 0.013])
        .rough(0.6)
        .set("spec", 0.3)
        .named("groove")
}
/// The chapter track's flange, satin black.
pub fn lacquer_black() -> Mat {
    mat::matte([0.0035, 0.0035, 0.004]).rough(0.26).named("lacquer_black")
}
/// Its sector from the shift point to the limiter, in oxblood.
pub fn lacquer_red() -> Mat {
    mat::matte([0.20, 0.004, 0.008]).rough(0.26).named("lacquer_red")
}
/// Walls in shadow.
pub fn wall() -> Mat {
    mat::matte([0.012, 0.012, 0.014]).named("wall")
}
/// Slots and wells: unlit black.
pub fn recess() -> Mat {
    mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess")
}
/// Thin-ply carbon on a part whose origin is `at` (anchor-relative px): satin, no clear coat, its
/// fibres lying as the ply map says, so the bands trade places as the light swings. `light` is the
/// reflectance of the brightest ply.
pub fn ply(name: &str, map: &PlyMap, at: [f32; 2], light: f32) -> Mat {
    let [dark, light] = PlyMap::greys(0.006, light);
    // The map's tile runs right and down from the envelope's corner; Blender's v runs up.
    let origin = [map.corner[0] - at[0], -(map.corner[1] - at[1] + map.tile)];
    mat::forged(&map.colour.to_string_lossy(), map.tile)
        .named(name)
        .rough(0.32)
        .set("direction", map.direction.to_string_lossy().as_ref())
        .set("origin_px", serde_json::json!(origin))
        .set("coat", 0.0)
        .set("dark", dark)
        .set("light", light)
        .set("aniso", 0.35)
        .set("sparkle", 1.0)
        // Not read by Blender: other pictures under the same names make another scene.
        .set("stamp", map.stamp.as_str())
}
/// Rose gold: the flats, polished soft enough that the light runs out along them.
pub fn rose() -> Mat {
    mat::polished(ROSE).rough(0.19).named("rose_satin")
}
/// Rose gold, polished.
pub fn rose_edge() -> Mat {
    mat::polished(ROSE_EDGE).rough(0.13).named("rose_polished")
}
/// The rev hand's land and its polished edge.
pub fn hand_gold() -> Mat {
    mat::polished(HAND_GOLD).rough(0.19).named("hand_satin")
}
pub fn hand_gold_edge() -> Mat {
    mat::polished(HAND_GOLD_EDGE).rough(0.13).named("hand_polished")
}
/// The bowl the ruby sits in: rose gold, polished soft enough that one side of it holds the light.
pub fn rose_bowl() -> Mat {
    mat::polished(ROSE_EDGE).rough(0.24).named("rose_bowl")
}
/// Steel, straight-grained: the limiter's stop.
pub fn steel() -> Mat {
    mat::brushed(STEEL)
        .rough(0.30)
        .set("aniso", 0.75)
        .set("grain", 0.7)
        .set("across", true)
        .named("steel_satin")
}
/// Steel, turned and left grey: the column wheel's ratchet, which lies in the dark between its tops.
pub fn ratchet() -> Mat {
    mat::spun(STEEL.map(|c| 0.4 * c))
        .rough(0.34)
        .set("aniso", 0.85)
        .set("grain", 0.7)
        .set("across", true)
        .named("ratchet")
}
/// Steel, lapped flat: the tops of the seven columns, evenly lit and all alike on reference 14.
pub fn column_top() -> Mat {
    mat::polished(STEEL_EDGE)
        .rough(0.20)
        .set("across", true)
        .named("column_top")
}
/// Steel, turned: the split-seconds wheel's ring.
pub fn wheel() -> Mat {
    mat::spun(STEEL)
        .rough(0.24)
        .set("aniso", 0.88)
        .set("grain", 0.8)
        .set("across", true)
        .named("steel_wheel")
}
/// Steel, straight-grained, finely, as on reference 12: the clamp's arms.
pub fn arm() -> Mat {
    mat::brushed(STEEL)
        .rough(0.32)
        .set("aniso", 0.75)
        .set("grain", 0.35)
        .set("across", true)
        .named("arm_grain")
}
/// Titanium, straight-grained: the bridge.
pub fn bridge() -> Mat {
    mat::brushed(TITANIUM)
        .rough(0.32)
        .set("aniso", 0.8)
        .set("grain", 0.9)
        .set("across", true)
        .named("bridge_grain")
}
/// Steel, polished edges.
pub fn steel_edge() -> Mat {
    mat::polished(STEEL_EDGE).rough(0.14).named("steel_polished")
}
/// Steel turned smooth, with no grain to be seen: the pins in the wheel's ring and their sinks. `share`
/// is how much of the polished steel's light it gives back.
pub fn smooth(name: &str, rough: f32, share: f32) -> Mat {
    mat::polished(STEEL_EDGE.map(|c| share * c)).rough(rough).named(name)
}
/// Steel, its edges broken on the stone: the wheel, whose 180 teeth would sparkle like beads if they
/// were polished.
pub fn wheel_edge() -> Mat {
    mat::polished(STEEL_EDGE).rough(0.24).named("wheel_edge")
}
/// Heat-blued steel, as measured on reference 03: the screws.
pub fn blued() -> Mat {
    mat::polished([0.098, 0.26, 0.73]).rough(0.18).named("blued")
}
/// The split hand's blue.
pub const BLUED: [f32; 3] = [0.065, 0.18, 0.52];
/// Heat-blued steel, finer: the split hand.
pub fn blued_edge() -> Mat {
    mat::polished(BLUED).rough(0.15).named("blued_edge")
}
/// The movement's floor, far under the wheel.
pub fn floor() -> Mat {
    mat::matte([0.010, 0.010, 0.011])
        .rough(0.6)
        .set("spec", 0.2)
        .named("floor")
}
/// The floor of the shift counter: black metal, turned.
pub fn counter_floor() -> Mat {
    mat::spun([0.150, 0.148, 0.145])
        .rough(0.30)
        .set("aniso", 0.92)
        .set("grain", 1.0)
        .set("across", true)
        .named("counter_floor")
}
/// A lamp burning in one colour channel (0 red, 1 green, 2 blue), so that one render holds three.
pub fn lamp(channel: usize) -> Mat {
    let color = [0, 1, 2].map(|c| if c == channel { 1.0 } else { 0.0 });
    mat::emissive(color, super::LAMP).named(["lamp_r", "lamp_g", "lamp_b"][channel.min(2)])
}
/// Day lume.
pub fn lume() -> Mat {
    mat::matte([0.80, 0.76, 0.64]).rough(0.8).named("lume")
}
/// The double baton's blocks of lume before their light comes on: a dark warm grey.
pub fn lume_off() -> Mat {
    mat::matte([0.050, 0.0475, 0.0415])
        .rough(0.65)
        .set("spec", 0.4)
        .named("lume_off")
}
/// The ruby, pink as a watch's synthetic one is: on references 03 and 12 its green is 0.2 of its red
/// and its blue 0.38 to 0.57.
pub fn ruby() -> Mat {
    mat::jewel([0.50, 0.09, 0.25], RUBY_GLOW, 8.4)
        .set("emit", serde_json::json!([1.0, 0.19, 0.48]))
        .named("ruby")
}
/// The ruby's oil sink, deep in the stone.
pub fn ruby_deep() -> Mat {
    mat::jewel([0.15, 0.010, 0.05], 0.6 * RUBY_GLOW, 8.4)
        .set("emit", serde_json::json!([0.34, 0.03, 0.12]))
        .named("ruby_deep")
}
/// The dial: black metal turned round the hands' pivot, so that a fan of light lies on it.
pub fn dial() -> Mat {
    mat::spun([0.085, 0.086, 0.092])
        .rough(0.42)
        .set("aniso", 0.9)
        .set("grain", 0.8)
        .set("across", true)
        .named("dial_black")
}
/// The edge of the dial's opening: black titanium, blasted, and polished at its corner.
pub fn opening() -> Mat {
    mat::machined_alu()
        .color([0.085, 0.086, 0.096])
        .rough(0.36)
        .named("opening_satin")
}
/// See [`opening`].
pub fn opening_corner() -> Mat {
    mat::polished([0.24, 0.24, 0.265]).rough(0.15).named("opening_corner")
}
/// The dark ledge a cutter leaves in an edge.
pub fn ledge() -> Mat {
    mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("ledge")
}
/// The land of the case's rim.
pub fn rim_land() -> Mat {
    mat::brushed(TITANIUM).rough(0.34).named("rim_land")
}
/// The sapphire: black, so a render of it holds only what it reflects.
pub fn crystal() -> Mat {
    Mat::new("dielectric", "crystal")
        .color([0.0, 0.0, 0.0])
        .rough(0.03)
        .set("spec", 0.98)
}
