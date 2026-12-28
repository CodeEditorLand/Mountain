//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetMemoryConfiguration: SetMemoryConfiguration

#[cfg(not(feature = "ReactorConfiguration"))]
impl Struct {

	/// Sets the in-memory configuration layer.
	///
	/// Default mode only: synchronous locked write. Under
	/// `ReactorConfiguration` this is the `async fn` below, which awaits the
	/// memory scope actor's replace reply.
	pub fn SetMemoryConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.MemoryConfiguration.lock();

			*guard = config;
		}

		dev_log!(
			"config",

			"[ConfigurationState] In-memory configuration updated"
		);
	}
}

#[cfg(feature = "ReactorConfiguration")]
impl Struct {

	/// Sets the in-memory configuration layer.
	///
	/// # Reactor mode
	///
	/// Under `ReactorConfiguration` this is an `async fn`: it sends a typed
	/// `Replace` command to the memory scope's own reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The default
	/// mode signature is the synchronous locked version.
	pub async fn SetMemoryConfiguration(&self, config:serde_json::Value) {
		self.MemoryConfiguration.Replace(config).await;

		dev_log!(
			"config",

			"[ConfigurationState] In-memory configuration updated"
		);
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
