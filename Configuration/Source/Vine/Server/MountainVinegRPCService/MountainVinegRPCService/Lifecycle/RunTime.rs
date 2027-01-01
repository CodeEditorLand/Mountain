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

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Accessor for the shared `ApplicationRunTime`. Notification atoms
	/// reach `Environment.ApplicationState.*` (provider registry, extension
	/// registry, scheduler) through this. Clone from `Arc` when the atom
	/// needs to keep it across an `.await` boundary.
	pub fn RunTime(&self) -> &Arc<ApplicationRunTime> { &self.RunTime }
}

use std::sync::Arc;

use super::super::MountainVinegRPCServiceMountainVinegRPCService;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
