//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestTLSService: TLS registration
//!
//! ## Contract
//!
//! - A TLS registration stores the explicit TLS port and `GetPort` returns it;
//!   the name, HTTP port, TLS flag and health-check path round-trip through
//!   lookup.

/// Proves a TLS service resolves its effective port to the TLS port and
/// round-trips its fields.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.RegisterWithOptions(
		"secure.service.land".to_string(),

		8080,

		Some(8443),

		true,

		Some("/health".to_string()),
	);

	let service = registry.lookup("secure.service.land").unwrap();

	assert_eq!(service.name, "secure.service.land");

	assert_eq!(service.port, 8080);

	assert_eq!(service.tls_port, Some(8443));

	assert!(service.use_tls);

	assert_eq!(service.GetPort(), 8443);

	assert_eq!(service.HealthCheckPath.as_deref(), Some("/health"));
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
