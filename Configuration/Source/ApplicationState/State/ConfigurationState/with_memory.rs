//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_memory: with_memory

impl Struct {
	/// Runs `Access` with the locked in-memory configuration layer (no clone).
	pub fn with_memory<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.MemoryConfiguration.lock();

		Access(&Guard)
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		State::ConfigurationState::Struct,
	},
	dev_log,
};
