//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Lifecycle::RunTime: runtime accessor
//!
//! ## Contract
//!
//! - `RunTime(&self) -> &Arc<ApplicationRunTime>`: accessor for the shared
//!   `ApplicationRunTime`.
//!
//! ## Limits
//!
//! - Thin read only; clone the `Arc` when keeping it across an `.await`.

use std::sync::Arc;

use super::super::Struct;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

impl Struct {

	/// Accessor for the shared `ApplicationRunTime`. Notification atoms
	/// reach `Environment.ApplicationState.*` (provider registry, extension
	/// registry, scheduler) through this. Clone from `Arc` when the atom
	/// needs to keep it across an `.await` boundary.
	pub fn RunTime(&self) -> &Arc<ApplicationRunTime> { &self.RunTime }
}
