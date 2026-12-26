//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestUnregister: unregister a service
//!
//! ## Contract
//!
//! - `MUST` prove `unregister` removes a registered service from lookup.

/// Proves `unregister` removes the service.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.register("test.service.land".to_string(), 8080, None);

	assert!(registry.lookup("test.service.land").is_some());

	registry.unregister("test.service.land");

	assert!(registry.lookup("test.service.land").is_none());
}

use super::super::Struct as ServiceRegistry;
