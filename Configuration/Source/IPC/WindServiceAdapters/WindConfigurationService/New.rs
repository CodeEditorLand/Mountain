//! # LibraryMountain::IPC::WindServiceAdapters::WindConfigurationService::New: creates a service over `provider`

impl WindServiceAdaptersWindConfigurationService {
	/// Creates a service over `provider`.
	pub fn new(
		provider: Arc<dyn Configuration::Provider::ConfigurationProvider>,
	) -> Self {
		Self { provider }
	}
}

use super::*;
