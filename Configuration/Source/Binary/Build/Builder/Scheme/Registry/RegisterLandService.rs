//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry::RegisterLandService: register a domain
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Port>)`: registers a local service domain with a `/health`
//!   path; logs and returns when the registry is not initialized.
//!
//! ## Limits
//!
//! - Does not report failure to the caller.

/// Register a service with the land:// scheme
///
/// This helper function makes it easy to register local services.
///
/// # Parameters
///
/// - `name`: Domain name (e.g., "code.editor.land")
/// - `port`: Local port where the service is listening
pub fn Fn(name:&str, port:u16) {

	M!(Let_Some(GetServiceRegistry::Fn(), registry, {
		dev_log!(
			"lifecycle",

			"error: [Scheme] Service registry not initialized"
		);

		return;
	}))
	.register(name.to_string(), port, Some("/health".to_string()));

	dev_log!("lifecycle", "[Scheme] Registered service: {} -> {}", name, port);
}

use super::GetServiceRegistry;

use crate::dev_log;
