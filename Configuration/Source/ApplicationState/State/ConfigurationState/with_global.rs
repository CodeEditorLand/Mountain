//! # LibraryMountain::ApplicationState::State::ConfigurationState::with_global: with_global

impl Struct {

	/// Runs `Access` with the current global configuration tree (no clone).
	///
	/// Synchronous in both modes. Default mode holds the shared tree's lock
	/// for the duration of `Access`; `ReactorConfiguration` mode borrows the
	/// latest immutable snapshot without taking a mutex.
	pub fn with_global<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		#[cfg(feature = "ReactorConfiguration")]
		{
			self.GlobalConfiguration.Read(Access)
		}

		#[cfg(not(feature = "ReactorConfiguration"))]
		{
			let Guard = self.GlobalConfiguration.lock();

			Access(&Guard)
		}
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

#[cfg(not(feature = "ReactorConfiguration"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		State::ConfigurationState::Struct,
	},
	dev_log,
};
