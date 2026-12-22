//! Sim Input Trace (`ClusterTheme::SimInputTrace`), catalog row 59.
//! Motorsport category, Race Dash family, cockpit and hood.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

// The dash's logic, written and tested ahead of its drawing code (which waits for the plates).
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod geom;
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod line;
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod reading;
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod revs;
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod shade;
#[cfg(test)]
#[allow(dead_code, reason = "the drawing code that uses it follows the plates")]
mod trace;

/// Sim Input Trace (scaffold).
#[derive(Debug, Clone)]
pub struct SimInputTrace {
    scaffold: Scaffold,
}

impl SimInputTrace {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::SimInputTrace),
        }
    }
}

impl Cluster for SimInputTrace {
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
    Box::new(SimInputTrace::new(setup))
}
