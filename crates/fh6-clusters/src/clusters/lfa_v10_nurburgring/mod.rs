//! LFA V10 Nürburgring (`ClusterTheme::LfaV10Nurburgring`), catalog row 10.
//! Supercar category, Classic Analog family, cockpit.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
//!
//! `face`, `scale`, `revs`, `motion` and `readouts` hold the dash's finished logic. Until the dash
//! draws with them they are compiled for their tests only.
#[cfg(test)]
#[allow(dead_code, reason = "the dash does not draw with it yet")]
mod face;
#[cfg(test)]
#[allow(dead_code, reason = "the dash does not draw with it yet")]
mod motion;
#[cfg(test)]
#[allow(dead_code, reason = "the dash does not draw with it yet")]
mod readouts;
#[cfg(test)]
#[allow(dead_code, reason = "the dash does not draw with it yet")]
mod revs;
#[cfg(test)]
#[allow(dead_code, reason = "the dash does not draw with it yet")]
mod scale;

use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// LFA V10 Nürburgring (scaffold).
#[derive(Debug, Clone)]
pub struct LfaV10Nurburgring {
    scaffold: Scaffold,
}

impl LfaV10Nurburgring {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::LfaV10Nurburgring),
        }
    }
}

impl Cluster for LfaV10Nurburgring {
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
    Box::new(LfaV10Nurburgring::new(setup))
}
