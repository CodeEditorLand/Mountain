//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::RegisterWithOptions: full registration
//!
//! ## Contract
//!
//! - `RegisterWithOptions(<Name>, <Port>, <TLSPort>, <UseTLS>,
//!   <HealthCheckPath>)`: builds a `LocalService::ServiceRegistryLocalService` and stores it under
//!   `Name`; an existing registration with the same name is overwritten; logs
//!   when TLS is requested without a certificate manager.
//!
//! ## Limits
//!
//! - Never returns an error; a failed insert is ignored.

impl ServiceRegistryServiceRegistry {

	/// Registers a service with optional TLS settings.
	///
	/// An existing registration with the same `name` is overwritten.
	///
	/// # Examples
	///
	/// ```rust
	/// # use LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry;
	/// # let registry = ServiceRegistry::new();
	/// // Register with TLS enabled
	/// registry.RegisterWithOptions(
	/// 	"code.editor.land".to_string(),
	/// 	8080,
	/// 	None, // Use default TLS port (9080)
	/// 	true,
	/// 	Some("/health".to_string()),
	/// );
	/// ```
	pub fn RegisterWithOptions(
		&self,

		name:String,

		port:u16,

		tls_port:Option<u16>,

		use_tls:bool,

		HealthCheckPath:Option<String>,
	) {
		dev_log!(
			"lifecycle",

			"[ServiceRegistry] Registering service: {} -> HTTP:{}, TLS:{}, \
			 use_tls:{}",
			name,

			port,

			tls_port.unwrap_or(port + 1000),

			use_tls
		);

		let service = LocalService {
			HealthCheckPath,

			name:name.clone(),

			port,

			tls_port,

			use_tls,
		};

		// Pre-provision TLS certificate if needed
		if use_tls {
			match &self.cert_manager {
				Some(cert_manager) => {
					// NOTE: TLS certificate is generated on-demand when needed
					dev_log!(
						"lifecycle",

						"[ServiceRegistry] TLS will be provisioned on-demand \
						 for {}",
						name
					);
				},

				None => {
					dev_log!(
						"lifecycle",

						"warn: [ServiceRegistry] Service {} requested TLS but \
						 no certificate manager available",
						name
					);
				},
			}
		}

		// Check if service already exists
		if self.services.contains_key(&name) {
			dev_log!(
				"lifecycle",

				"warn: [ServiceRegistry] Service {} already registered, \
				 overwriting",
				name
			);
		}

		let _ = self.services.insert(name.clone(), service);

		dev_log!(
			"lifecycle",

			"[ServiceRegistry] Service {} registered successfully",

			name
		);
	}
}

use super::ServiceRegistryServiceRegistry;

use crate::{
	Binary::Build::Builder::ServiceRegistry::LocalService::ServiceRegistryLocalService as LocalService,
	dev_log,
};
