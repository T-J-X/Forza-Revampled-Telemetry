//! AR Nav Wayfinder (`ClusterTheme::ArNavWayfinder`), catalog row 17.
//! Apple Vision category, ADAS & HUD family, cockpit and hood.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

// Tested on their own until the dash that draws them replaces the scaffold.
#[cfg(test)]
mod guide;
#[cfg(test)]
mod revs;
#[cfg(test)]
mod road_memory;
#[cfg(test)]
mod view;

/// AR Nav Wayfinder (scaffold).
#[derive(Debug, Clone)]
pub struct ArNavWayfinder {
    scaffold: Scaffold,
}

impl ArNavWayfinder {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::ArNavWayfinder),
        }
    }
}

impl Cluster for ArNavWayfinder {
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
    Box::new(ArNavWayfinder::new(setup))
}
