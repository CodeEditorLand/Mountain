//! # LibraryMountain::RunTime::Execute::ReactorLanes::Capacity: per-lane permit bounds adapter
//!
//! ## Contract
//!
//! - `Interactive` 64, `Normal` 128, `Background` 32: default permit counts for
//!   the three lanes, re-exported from `Hosted::Execution::Capacity`.
//! - `Base(Lane)` returns the compiled default for a Mountain lane; `Fn(Lane)`
//!   returns the configured override or that default through the one owner.
//! - `LAND_REACTOR_LANES_INTERACTIVE_CAPACITY`,
//!   `LAND_REACTOR_LANES_NORMAL_CAPACITY` and
//!   `LAND_REACTOR_LANES_BACKGROUND_CAPACITY` are read once by the owner's
//!   environment reader; this adapter performs no raw environment read.
//!
//! ## Limits
//!
//! - An unparsable, zero or negative override is ignored and the compiled
//!   default applies.
//! - Overrides are read when a `Handle` is created; the process-wide handle
//!   reads them once on first use.

pub use Hosted::Execution::Capacity::{Background, Interactive, Normal};

/// Returns the compiled default permit count for `Lane`.
pub fn Base(Lane: Lane) -> usize {
	Hosted::Execution::Capacity::Base(Lane.Class())
}

/// Returns the configured permit count for `Lane`.
pub fn Fn(Lane: Lane) -> usize { Hosted::Execution::Capacity::Fn(Lane.Class()) }

use super::Lane::ReactorLanesLaneEnum as Lane;
