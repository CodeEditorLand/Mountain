//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_memory: with_memory

impl StateConfigurationState {
	/// Runs `Access` with the current in-memory configuration layer (no
	/// clone).
	///
	/// Synchronous in both modes. Default mode holds the shared layer's lock
	/// for the duration of `Access`; `ReactorConfiguration` mode borrows the
	/// latest immutable snapshot without taking a mutex.
	pub fn with_memory<R>(
		&self,

		Access: impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		#[cfg(feature = "ReactorConfiguration")]
		{
			self.MemoryConfiguration.Read(Access)
		}

		#[cfg(not(feature = "ReactorConfiguration"))]
		{
			let Guard = self.MemoryConfiguration.lock();

			Access(&Guard)
		}
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorConfiguration"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		State::ConfigurationState::StateConfigurationState,
	},
	dev_log,
};
