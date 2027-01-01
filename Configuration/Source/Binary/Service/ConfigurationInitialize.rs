//! # LibraryMountain::Binary::Service::ConfigurationInitialize: configuration load
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Result<(), String>`: initialises and merges the
//!   application configurations via
//!   `ConfigurationProvider::Loading::Load::Fn::Fn`.
//! - Refuses a merge failure: logged and returned as `Err("Failed to initialize
//!   and merge configurations: <Error>")` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not read or validate configuration itself;
//!   `Environment::ConfigurationProvider::Loading` owns the merge.

/// Initialises and merges the application configurations.
///
/// # Errors
///
/// Returns `Err("Failed to initialize and merge configurations: <Error>")`
/// when the configuration provider fails; the error is also logged.
pub async fn Fn(
	Environment:&std::sync::Arc<MountainEnvironment>,
) -> Result<(), String> {

	match initialize_and_merge_configurations(Environment).await {
		Ok(()) => {
			dev_log!(
				"config",

				"[Config] [Initialize] Configuration initialized and merged \
				 successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!("config", "error: [Config] [Initialize] Failed: {}", e);

			Err(format!("Failed to initialize and merge configurations: {}", e))
		},
	}
}

use crate::{
	Environment::{
		ConfigurationProvider::Loading::Load::Fn::Fn as initialize_and_merge_configurations,
		MountainEnvironment::MountainEnvironment,
	},
	dev_log,
};
