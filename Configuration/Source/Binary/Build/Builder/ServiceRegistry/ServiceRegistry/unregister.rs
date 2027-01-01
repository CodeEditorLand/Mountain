//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::unregister: remove a service
//!
//! ## Contract
//!
//! - `unregister(<Name>) -> Option<LocalService::ServiceRegistryLocalService>`: removes and returns
//!   the service, or `None` when it was not registered.
//!
//! ## Limits
//!
//! - Logs the attempt; no error channel.

impl ServiceRegistryServiceRegistry {

	/// Remove a service from the registry
	///
	/// # Parameters
	///
	/// - `name`: Domain name of the service to remove
	///
	/// # Returns
	///
	/// - `Some(LocalService)` if service was removed
	/// - `None` if service was not found
	pub fn unregister(&self, name:&str) -> Option<LocalService> {
		dev_log!(
			"lifecycle",

			"[ServiceRegistry] Unregistering service: {}",

			name
		);

		self.services.remove(name)
	}
}

use super::ServiceRegistryServiceRegistry;

use crate::{
	Binary::Build::Builder::ServiceRegistry::LocalService::ServiceRegistryLocalService as LocalService,
	dev_log,
};
