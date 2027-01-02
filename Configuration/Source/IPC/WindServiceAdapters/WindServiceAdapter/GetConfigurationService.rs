//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter::GetConfigurationService: builds the Wind configuration service from the runtime's configuration provider

impl WindServiceAdaptersWindServiceAdapter {
	/// Builds the Wind configuration service from the runtime's configuration
	/// provider.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetConfigurationService(
		&self,
	) -> Result<WindConfigurationService, String> {
		dev_log!(
			"ipc",
			"[WindServiceAdapters] Getting Wind configuration service"
		);

		Ok(WindConfigurationService::new({
			let Eliminated: Arc<
				dyn Configuration::Provider::ConfigurationProvider,
			> = self.runtime.Environment.Require();

			Eliminated
		}))
	}
}

use super::*;
