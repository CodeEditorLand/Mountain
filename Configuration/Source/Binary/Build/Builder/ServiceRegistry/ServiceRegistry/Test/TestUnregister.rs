//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestUnregister: unregister a service
//!
//! ## Contract
//!
//! - `unregister` removes and returns the registered service; lookup no longer
//!   finds it and a second unregister of the same name returns `None` (absence
//!   is explicit).

/// Proves `unregister` removes the service and is idempotent for absence.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.register("test.service.land".to_string(), 8080, None);

	assert!(registry.lookup("test.service.land").is_some());

	let Removed = registry.unregister("test.service.land");

	assert_eq!(Removed.as_ref().map(|Each| Each.port), Some(8080));

	assert!(registry.lookup("test.service.land").is_none());

	assert!(registry.unregister("test.service.land").is_none());

	assert!(registry.AllServices().is_empty());
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
