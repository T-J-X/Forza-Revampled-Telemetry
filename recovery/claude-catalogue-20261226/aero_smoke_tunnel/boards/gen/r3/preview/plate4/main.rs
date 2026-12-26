pub use heroshim::{comfy, ctx, error, hero, img, ledger, paths};
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-aero-smoke-tunnel-d67de8/tools/asset-forge/src/recipes"] pub mod recipes { pub mod aero_smoke_tunnel; }
fn main() { let _ = recipes::aero_smoke_tunnel::build(&mut ctx::Ctx { paths: () }); }
