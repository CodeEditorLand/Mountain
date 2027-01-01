//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::UsesTLS: TLS predicate
//!
//! ## Contract
//!
//! - `UsesTLS(<Name>) -> bool`: true when the service is registered and
//!   configured to use TLS; false for an unknown name.
//!
//! ## Limits
//!
//! - Reads the stored flag only; does not verify the certificate.

impl ServiceRegistryServiceRegistry {
	/// Check if a service uses TLS
	///
	/// # Parameters
	///
	/// - `name`: Domain name of the service
	///
	/// # Returns
	///
	/// `true` if the service is configured to use TLS, `false` otherwise
	pub fn UsesTLS(&self, name: &str) -> bool {
		self.lookup(name).map(|s| s.use_tls).unwrap_or(false)
	}
}

use super::ServiceRegistryServiceRegistry;
