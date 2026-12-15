//! Pagani Horologerie (`ClusterTheme::PaganiHorologerie`), catalog row 8.
//! Hypercar category, Classic Analog family, cockpit.
//!
//! **Scaffold.** Draws the shared Phase 7 under-construction frame (`common::scaffold`) until the
//! dash thread replaces this module with the dash described in `spec.md`
//! (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`).
//!
//! **Build in progress (2026-12-15).** The models below are written and tested ahead of the
//! drawing, which waits for the plate to pass stage 4 of the pipeline (Tools · Asset check):
//! [`geom`] (the zone table from board v3), [`scale`] (both dials, the per-car rev scale and the
//! live red zone), [`stages`] (the four rev stages in the chapter ring, the drum lip and the hub
//! lamp), [`needles`] (springs and the start-up sweep), [`drum`] (the rolling gear),
//! [`porthole`] (the crown wheels geared to their needles) and [`readout`] (the screen's
//! figures).
pub(crate) mod drum;
pub(crate) mod geom;
pub(crate) mod hardware;
pub(crate) mod needles;
pub(crate) mod porthole;
pub(crate) mod readout;
pub(crate) mod scale;
pub(crate) mod stages;

use crate::common::scaffold::Scaffold;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{Cluster, FrameInput, Layout, Painter};

/// Pagani Horologerie (scaffold).
#[derive(Debug, Clone)]
pub struct PaganiHorologerie {
    scaffold: Scaffold,
    /// Plate v4.2 and its sprites, loaded once (Tools · Asset check PASS, 2026-12-15).
    #[allow(dead_code)] // composited by `draw` once Lead · Design's 1:1 look passes (stage 4)
    sprites: hardware::Sprites,
}

impl PaganiHorologerie {
    /// Builds the cluster and loads its sprites once.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let scaffold = Scaffold::new(setup, ClusterTheme::PaganiHorologerie);
        let sprites = hardware::Sprites::load(setup);
        Self { scaffold, sprites }
    }
}

impl Cluster for PaganiHorologerie {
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
    Box::new(PaganiHorologerie::new(setup))
}
