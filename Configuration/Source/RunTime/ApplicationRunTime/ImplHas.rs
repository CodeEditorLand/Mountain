//! # LibraryMountain::RunTime::ApplicationRunTime::ImplHas: capability provider
//!
//! ## Contract
//!
//! - `Has::EnvironmentHas` exposes the shared `MountainEnvironment` handle through
//!   `GetEnvironment`.
//!
//! ## Limits
//!
//! - Returns a shared clone of the handle, not a copy of the environment.

impl Has::EnvironmentHas for RunTimeApplicationRunTime {

	/// Capability provider exposed by the runtime.
	type EnvironmentType = MountainEnvironment;

	/// Returns a shared clone of the runtime's environment handle.
	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType> {
		self.Environment.clone()
	}
}

use std::sync::Arc;

use Common::Environment::Has;

use super::RunTimeApplicationRunTime;

use crate::Environment::MountainEnvironment::MountainEnvironment;
