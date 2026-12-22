//! Bugatti Tourbillon (`ClusterTheme::BugattiTourbillon`), catalog row 9.
//! Hypercar category, Classic Analog family, cockpit.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// Bugatti Tourbillon (scaffold).
#[derive(Debug, Clone)]
pub struct BugattiTourbillon {
    scaffold: Scaffold,
}

impl BugattiTourbillon {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        for (family, weight) in [("Josefin Sans", 400), ("Jost", 500)] {
            if let Some(face) = setup.fonts.find(family, weight, false) {
                setup.fonts.ensure_preloaded(face);
            }
        }
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::BugattiTourbillon),
        }
    }
}

impl Cluster for BugattiTourbillon {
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
    Box::new(BugattiTourbillon::new(setup))
}
