//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_workspace: with_workspace

impl StateConfigurationState {
	/// Runs `Access` with the current workspace configuration tree (no clone).
	///
	/// Synchronous in both modes. Default mode holds the shared tree's lock
	/// for the duration of `Access`; `ReactorConfiguration` mode borrows the
	/// latest immutable snapshot without taking a mutex.
	pub fn with_workspace<R>(
		&self,

		Access: impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		#[cfg(feature = "ReactorConfiguration")]
		{
			self.WorkspaceConfiguration.Read(Access)
		}

		#[cfg(not(feature = "ReactorConfiguration"))]
		{
			let Guard = self.WorkspaceConfiguration.lock();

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
