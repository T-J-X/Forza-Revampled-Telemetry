//! The nerve cell of board r7: one neuron, lampworked in glass, as the plates the dash adds up.
//!
//! The dash shows the cell unlit and lets its own light climb it with the revs. So the cell is
//! rendered in parts: the unlit glass under three light keys (the G-swing), and the light of each
//! part alone in neutral white, which the dash tints with the driver's colour.
//!
//! 1. [`skin`]: the cell grows from [`SEED`] ([`GROW`]); its glass is one distance field of round
//!    cones melted into each other, hollow in the body, meshed with OpenVDB ([`MESH`]). Blender's
//!    own Python runs it on the processor: about six minutes, no GPU.
//! 2. [`render`]: seven Cycles passes at [`SCALE`] image px per 4K px ([`SCENE`]), about eleven
//!    minutes under the GPU lock. The EXR files are the masters.
//! 3. [`write_plates`]: averages the passes to 1:1, grades the unlit ones to the static caps, and
//!    packs and crops the light into the runtime files.
//!
//! Steps 1 and 2 are cached by fingerprint, so a rebuild with nothing changed costs neither.
use super::{DIR, MASTERS_SUB};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Seed of the whole cell; `tree.rs` in the dash holds the same fibres as fixed arrays.
const SEED: u32 = 370_037;
/// Edge of one voxel of the glass's distance field (4K px): a hair rod is two across.
const VOXEL: f32 = 0.6;
/// The rendered frame in local 4K px (x, y, width, height): the cockpit envelope.
const FRAME: [i32; 4] = [-720, -320, 1440, 560];
/// Image px per 4K px of the masters: 4320 x 1680.
const SCALE: usize = 3;
/// Azimuths of the light rig: the rest key, then the two G-swing keys.
const KEYS: [i32; 3] = [-135, -160, -110];
/// Cycles samples of the unlit passes and of the light passes (each runtime px averages nine).
const SAMPLES: [u32; 2] = [96, 64];

/// Brightness of the unlit cell on the dash, times what Cycles rendered.
const REST_GAIN: f32 = 0.5;
/// The unlit cell's highlights roll off from here...
const REST_KNEE: f32 = 0.12;
/// ...towards here, so no static pixel passes 0.35 (DESIGN_BAR section 4).
const REST_TOP: f32 = 0.33;
/// Light above this level of a guide also burns white: the plate of its core.
const CORE_FROM: f32 = 0.55;
/// Light under this share of a plate's white is dropped: glass spreads a trace of every lamp over
/// the whole cell, which would only make the plates larger.
const LIGHT_FLOOR: f32 = 0.003;
/// Centre of the limiter's one piece (local 4K px), where the trunk enters the body.
const SPARK_AT: [f32; 2] = [-7.0, -66.0];
