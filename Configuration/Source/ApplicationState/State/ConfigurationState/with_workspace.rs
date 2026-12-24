//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_workspace: with_workspace

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Runs `Access` with the locked workspace configuration tree (no clone).
	pub fn with_workspace<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.WorkspaceConfiguration.lock();

		Access(&Guard)
	}
}
