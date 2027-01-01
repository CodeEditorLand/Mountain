//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalValue: SetGlobalValue

#[cfg(not(feature = "ReactorConfiguration"))]
impl StateConfigurationState {

	/// Sets a value in the global configuration at a dot-separated path,
	/// creating nested objects as needed.
	///
	/// Default mode only: synchronous locked mutation. Under
	/// `ReactorConfiguration` this is the `async fn` below, which awaits the
	/// global scope actor's replace reply.
	pub fn SetGlobalValue(&self, path:&str, value:serde_json::Value) {
		let mut config_guard = self.GlobalConfiguration.lock();

		// Move the tree into the DTO instead of cloning it: `SetValue` refuses
		// a too-deep path before mutating, so an error restores the original.
		let mut dto = MergedConfigurationStateDTO {
			Data:std::mem::take(&mut *config_guard),
		};

		let Outcome = dto.SetValue(path, value);

		*config_guard = dto.Data;

		drop(config_guard);

		match Outcome {
			Ok(()) => {
				dev_log!(
					"config",

					"[ConfigurationState] Global configuration value updated \
					 at: {}",
					path
				);
			},

			Err(e) => {
				dev_log!(
					"config",

					"warn: [ConfigurationState] Failed to set value at path \
					 '{}': {}",
					path,

					e
				);
			},
		}
	}
}

#[cfg(feature = "ReactorConfiguration")]
impl StateConfigurationState {

	/// Sets a value in the global configuration at a dot-separated path,
	/// creating nested objects as needed.
	///
	/// # Reactor mode
	///
	/// Under `ReactorConfiguration` this is an `async fn`: it reads the latest
	/// global snapshot, applies `MergedConfigurationStateDTO::SetValue` to a
	/// clone, then awaits a typed `Replace` command on the global scope's own
	/// reactor. The read-modify-write is ordered with other writes through
	/// this handle so concurrent updates do not lose keys. A refused path
	/// leaves the tree unchanged. The default mode signature is the
	/// synchronous locked mutation.
	pub async fn SetGlobalValue(&self, path:&str, value:serde_json::Value) {
		self.GlobalConfiguration
			.Update(|Current| {
				// Clone the latest snapshot into the DTO: `SetValue` refuses
				// an empty or too-deep path before mutating, so an error
				// leaves the clone unchanged and the replace is a no-op.
				let mut dto =
					MergedConfigurationStateDTO { Data:Current.clone() };

				match dto.SetValue(path, value) {
					Ok(()) => {
						dev_log!(
							"config",

							"[ConfigurationState] Global configuration value \
							 updated at: {}",
							path
						);
					},

					Err(e) => {
						dev_log!(
							"config",

							"warn: [ConfigurationState] Failed to set value at \
							 path '{}': {}",
							path,

							e
						);
					},
				}

				dto.Data
			})
			.await;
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
