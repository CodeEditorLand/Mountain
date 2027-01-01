//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::LocalService: a registered local service
//!
//! ## Contract
//!
//! - `ServiceRegistryLocalService`: registered service record with name, HTTP
//!   port, optional TLS port, TLS flag and optional health-check path;
//!   `GetPort()` returns the TLS port or `port + 1000` when TLS is enabled.
//!
//! ## Limits
//!
//! - Carries data only; the registry owns lookup and health probing.

/// Returns the TLS or HTTP port for the service.
pub mod GetPort;

/// A local HTTP/HTTPS service registered with the `land://` scheme.
#[derive(Debug, Clone)]
pub struct ServiceRegistryLocalService {
	/// Domain name (for example `code.editor.land`).
	pub name: String,

	/// Local HTTP port where the service is listening.
	pub port: u16,

	/// Optional TLS port; `GetPort` falls back to `port + 1000`.
	pub tls_port: Option<u16>,

	/// Whether the service uses HTTPS.
	pub use_tls: bool,

	/// Optional health-check path (defaults to `/health` in `HealthCheck`).
	pub HealthCheckPath: Option<String>,
}
