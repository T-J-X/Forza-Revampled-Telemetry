//! Windshield HUD (`ClusterTheme::WindshieldHud`), catalog row 16.
//! Apple Vision category, ADAS & HUD family, raised HUD.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
// The logic of the dash, ahead of its drawing: the glass plate has to pass its asset check first
// (CLUSTERS-AGENTS.md, stage 4), and only then may the module draw anything but the scaffold.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "drawn once the glass plate passes its asset check")
)]
mod ahead;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "drawn once the glass plate passes its asset check")
)]
mod behind;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "drawn once the glass plate passes its asset check")
)]
mod depth;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "drawn once the glass plate passes its asset check")
)]
mod tape;

use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// Windshield HUD (scaffold).
#[derive(Debug, Clone)]
pub struct WindshieldHud {
    scaffold: Scaffold,
}

impl WindshieldHud {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::WindshieldHud),
        }
    }
}

impl Cluster for WindshieldHud {
    fn update(&mut self, input: &FrameInput<'_>) {
        self.scaffold.update(input);
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        self.scaffold.draw(p, layout);
    }

    fn animating(&self) -> bool {
        self.scaffold.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(WindshieldHud::new(setup))
}
