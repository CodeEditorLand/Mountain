//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry::InitServiceRegistry: initialize the registry
//!
//! ## Contract
//!
//! - `Fn(<ServiceRegistry>)`: stores the global registry; logs and returns when
//!   the lock is poisoned.
//!
//! ## Limits
//!
//! - No error channel; a poisoned lock leaves the previous value untouched.

/// Initialize the global service registry
///
/// This must be called once during application setup before any land://
/// requests.
pub fn Fn(registry:ServiceRegistry) {

	let Ok(mut registry_lock) = Registry.write() else {
		dev_log!("lifecycle", "error: [Scheme] service registry lock poisoned");

		return;
	};

	*registry_lock = Some(registry);
}

use super::Registry::Static as Registry;

use crate::{
	Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry,
	dev_log,
};
