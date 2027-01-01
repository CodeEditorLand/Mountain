//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::register: plain-HTTP registration
//!
//! ## Contract
//!
//! - `register(<Name>, <Port>, <HealthCheckPath>)`: registers a plain-HTTP
//!   service through `RegisterWithOptions` with no TLS.
//!
//! ## Limits
//!
//! - Overwrites an existing registration; no error channel.

impl ServiceRegistryServiceRegistry {
	/// Registers a plain-HTTP service with an optional health-check path.
	///
	/// # Examples
	///
	/// ```rust
	/// # use LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry;
	/// # let registry = ServiceRegistry::new();
	/// registry.register(
	/// 	"code.editor.land".to_string(),
	/// 	8080,
	/// 	Some("/health".to_string()),
	/// );
	/// ```
	pub fn register(
		&self,

		name: String,

		port: u16,

		HealthCheckPath: Option<String>,
	) {
		self.RegisterWithOptions(name, port, None, false, HealthCheckPath);
	}
}

use super::ServiceRegistryServiceRegistry;
