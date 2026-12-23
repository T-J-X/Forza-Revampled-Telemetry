//! Lightpainter (`ClusterTheme::Lightpainter`), catalog row 41.
//! Apple Vision category, ADAS & HUD family, cockpit and hood.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
//!
//! The dash's own maths stand in their modules with their tests, and reach the build with its
//! drawing: the road on film (`trail`, `odometer`, `shots`), the camera (`lens`, `film`), the road in
//! its picture (`road`, lit by `light`) and the rail's scale (`stops`).
#[cfg(test)]
mod atlas;
#[cfg(test)]
mod drive;
#[cfg(test)]
mod film;
#[cfg(test)]
mod lens;
#[cfg(test)]
mod light;
#[cfg(test)]
mod odometer;
#[cfg(test)]
mod road;
#[cfg(test)]
mod shots;
#[cfg(test)]
mod stops;
#[cfg(test)]
mod strips;
#[cfg(test)]
mod trail;

use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// Lightpainter (scaffold).
#[derive(Debug, Clone)]
pub struct Lightpainter {
    scaffold: Scaffold,
}

impl Lightpainter {
    /// Builds the cluster (loads nothing yet).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        Self {
            scaffold: Scaffold::new(setup, ClusterTheme::Lightpainter),
        }
    }
}

impl Cluster for Lightpainter {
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
    Box::new(Lightpainter::new(setup))
}
