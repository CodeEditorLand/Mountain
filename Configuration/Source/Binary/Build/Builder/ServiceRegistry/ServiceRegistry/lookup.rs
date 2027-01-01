//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::lookup: lookup a service
//!
//! ## Contract
//!
//! - `lookup(<Name>) -> Option<LocalService::ServiceRegistryLocalService>`: returns a clone of the
//!   registered service, or `None` when unknown.
//!
//! ## Limits
//!
//! - Logs hit and miss; clones the record.

impl ServiceRegistryServiceRegistry {

	/// Looks up a service by domain name and returns a clone.
	///
	/// # Examples
	///
	/// ```rust
	/// # use LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry;
	/// # let registry = ServiceRegistry::new();
	/// let service = registry.lookup("code.editor.land");
	/// if let Some(svc) = service {
	/// 	println!("Service running on port {}", svc.port);
	/// }
	/// ```
	pub fn lookup(&self, name:&str) -> Option<LocalService> {
		dev_log!("lifecycle", "[ServiceRegistry] Looking up service: {}", name);

		let service = self.services.get_cloned(name);

		if service.is_some() {
			dev_log!("lifecycle", "[ServiceRegistry] Service {} found", name);
		} else {
			dev_log!(
				"lifecycle",

				"[ServiceRegistry] Service {} not found",

				name
			);
		}

		service
	}
}

use super::ServiceRegistryServiceRegistry;

use crate::{
	Binary::Build::Builder::ServiceRegistry::LocalService::ServiceRegistryLocalService as LocalService,
	dev_log,
};
