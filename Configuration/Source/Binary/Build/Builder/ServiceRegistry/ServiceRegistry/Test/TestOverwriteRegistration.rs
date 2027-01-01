//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestOverwriteRegistration: overwrite registration
//!
//! ## Contract
//!
//! - Re-registering the same name replaces the record: the new port and
//!   health-check path win, the name appears once in `AllServices` (one owner
//!   per registered name), and the previous record is gone.

/// Proves a second registration replaces the first record and keeps one row
/// per name.
#[test]
fn Fn() {
	let registry = ServiceRegistry::new();

	registry.register(
		"test.service.land".to_string(),
		8080,
		Some("/old".to_string()),
	);

	registry.register(
		"test.service.land".to_string(),
		9090,
		Some("/new".to_string()),
	);

	let service = registry.lookup("test.service.land").unwrap();

	assert_eq!(service.port, 9090);

	assert_eq!(service.HealthCheckPath.as_deref(), Some("/new"));

	assert_eq!(
		registry
			.AllServices()
			.iter()
			.filter(|Each| Each.name == "test.service.land")
			.count(),
		1
	);
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
