//! Z Nismo Sport (`ClusterTheme::ZNismoSport`), catalog row 68.
//! Retro category, Modern Digital 2027 family, cockpit.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

// Written ahead of the look (`TASK.md`), so only the tests use them yet.
/// The three faces on the dash top.
#[cfg(test)]
mod faces;
/// How the needles move.
#[cfg(test)]
mod needles;
/// The screen's figures and the twin gauges' readings.
#[cfg(test)]
mod readouts;
/// The shift row.
#[cfg(test)]
mod row;
/// The rev counter's uneven scale.
#[cfg(test)]
mod scale;

/// Z Nismo Sport (scaffold).
#[derive(Debug, Clone)]
pub struct ZNismoSport {
    scaffold: Scaffold,
}

impl ZNismoSport {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::ZNismoSport),
        }
    }
}

impl Cluster for ZNismoSport {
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
    Box::new(ZNismoSport::new(setup))
}
