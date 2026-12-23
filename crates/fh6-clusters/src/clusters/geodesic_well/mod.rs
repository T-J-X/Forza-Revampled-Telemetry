//! Geodesic Well (`ClusterTheme::GeodesicWell`), catalog row 40.
//! Apple Vision category, ADAS & HUD family, cockpit and hood.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

pub mod field;
pub mod hoop;
pub mod mirror;
pub mod motion;
pub mod wire;

/// Geodesic Well (scaffold).
#[derive(Debug, Clone)]
pub struct GeodesicWell {
    scaffold: Scaffold,
}

impl GeodesicWell {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::GeodesicWell),
        }
    }
}

impl Cluster for GeodesicWell {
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
    Box::new(GeodesicWell::new(setup))
}
