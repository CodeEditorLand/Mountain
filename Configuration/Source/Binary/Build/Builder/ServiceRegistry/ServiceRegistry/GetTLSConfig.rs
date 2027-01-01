//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::GetTLSConfig: TLS configuration
//!
//! ## Contract
//!
//! - `GetTLSConfig(<Name>) -> Option<Arc<rustls::ServerConfig>>`: returns the
//!   certificate manager's server config when the service uses TLS and the
//!   manager is configured; `None` when the service is unknown, does not use
//!   TLS, the manager is absent, the lock is poisoned or the build fails.
//!
//! ## Limits
//!
//! - Logs lock poisoning; other failures return `None` silently.

impl ServiceRegistryServiceRegistry {

	/// Get TLS configuration for a service (if available)
	///
	/// # Parameters
	///
	/// - `name`: Domain name of the service
	///
	/// # Returns
	///
	/// - `Some(Arc<ServerConfig>)` if service uses TLS and certificate manager
	///   is available
	/// - `None` if service doesn't use TLS or certificate manager is not
	///   configured
	pub async fn GetTLSConfig(
		&self,

		name:&str,
	) -> Option<std::sync::Arc<rustls::ServerConfig>> {
		if !self.lookup(name)?.use_tls {
			return None;
		}

		let cert_manager = self.cert_manager.as_ref()?;

		let manager = cert_manager
			.lock()
			.map_err(|e| {
				dev_log!(
					"lifecycle",

					"error: [ServiceRegistry] Failed to acquire lock: {}",

					e
				);
			})
			.ok()?;

		manager.BuildServerConfig(name).await.ok()
	}
}

use super::ServiceRegistryServiceRegistry;

use crate::dev_log;
