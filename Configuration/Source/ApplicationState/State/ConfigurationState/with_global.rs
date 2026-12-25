//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_global: with_global

impl Struct {
	/// Runs `Access` with the locked global configuration tree (no clone).
	pub fn with_global<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.GlobalConfiguration.lock();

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
