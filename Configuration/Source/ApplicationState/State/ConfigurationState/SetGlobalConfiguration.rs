//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalConfiguration: SetGlobalConfiguration

#[cfg(not(feature = "ReactorConfiguration"))]
impl Struct {

	/// Sets the global configuration.
	///
	/// Default mode only: synchronous locked write. Under
	/// `ReactorConfiguration` this is the `async fn` below, which awaits the
	/// global scope actor's replace reply.
	pub fn SetGlobalConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.GlobalConfiguration.lock();

			*guard = config;
		}

		dev_log!("config", "[ConfigurationState] Global configuration updated");
	}
}

#[cfg(feature = "ReactorConfiguration")]
impl Struct {

	/// Sets the global configuration.
	///
	/// # Reactor mode
	///
	/// Under `ReactorConfiguration` this is an `async fn`: it sends a typed
	/// `Replace` command to the global scope's own reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The default
	/// mode signature is the synchronous locked version.
	pub async fn SetGlobalConfiguration(&self, config:serde_json::Value) {
		self.GlobalConfiguration.Replace(config).await;

		dev_log!("config", "[ConfigurationState] Global configuration updated");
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
