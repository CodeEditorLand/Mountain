//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestRegisterAndLookup: register and lookup
//!
//! ## Contract
//!
//! - `MUST` prove a registered service is returned by `lookup` with its name,
//!   port and health-check path preserved.

/// Proves a registered service round-trips through lookup.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.register(
		"test.service.land".to_string(),

		8080,

		Some("/health".to_string()),
	);

	let service = registry.lookup("test.service.land").unwrap();

	assert_eq!(service.name, "test.service.land");

	assert_eq!(service.port, 8080);

	assert_eq!(service.HealthCheckPath, Some("/health".to_string()));
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
