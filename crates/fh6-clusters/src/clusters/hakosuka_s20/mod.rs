//! Hakosuka S20 (`ClusterTheme::HakosukaS20`), catalog row 64.
//! Retro category, Classic Analog family, cockpit.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
// The models of board r6, tested on their own; nothing draws them until the plates have passed.
#[cfg_attr(not(test), allow(dead_code))]
mod counter;
#[cfg(test)]
mod drawn;
#[cfg_attr(not(test), allow(dead_code))]
mod drum;
#[cfg_attr(not(test), allow(dead_code))]
mod lamps;
#[cfg_attr(not(test), allow(dead_code))]
mod lights;
#[cfg_attr(not(test), allow(dead_code))]
mod needles;
#[cfg_attr(not(test), allow(dead_code))]
mod print;
#[cfg_attr(not(test), allow(dead_code))]
mod scale;
#[cfg_attr(not(test), allow(dead_code))]
mod wheels;

use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// Hakosuka S20 (scaffold).
#[derive(Debug, Clone)]
pub struct HakosukaS20 {
    scaffold: Scaffold,
}

impl HakosukaS20 {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::HakosukaS20),
        }
    }
}

impl Cluster for HakosukaS20 {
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
    Box::new(HakosukaS20::new(setup))
}
