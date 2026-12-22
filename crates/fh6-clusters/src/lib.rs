//! fh6-clusters: the cluster catalog ([`catalog::CATALOG`]), the cluster registry (contract v2,
//! [`registry::REGISTRY`]), one module per catalog cluster ([`clusters`]), shared components
//! ([`common`]), where each dash and its cover are drawn ([`placement`]), the review states and
//! motion sequence ([`review`]) and the two Phase 5 kit samples ([`kit`]). Every cluster draws with
//! `fh6-kit`.
//!
//! Phase 7 rule: a cluster chat edits only `src/clusters/<snake_name>/` (and its own assets and
//! goldens). The catalog, registry, theme enum, golden harness and `common/` are shared and are
//! changed only by the coordinator (or a catalog re-cut).
#![forbid(unsafe_code)]

pub mod binnacle;
pub mod catalog;
pub mod clusters;
pub mod common;
pub mod housing;
pub mod kit;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod no_gpu;
pub mod placement;
pub mod registry;
pub mod review;
pub mod weather;
