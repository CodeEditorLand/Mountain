//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestAllServices: list all services
//!
//! ## Contract
//!
//! - `MUST` prove `AllServices` returns every registered service.

/// Proves `AllServices` lists both registered services.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.register("service1.land".to_string(), 8080, None);

	registry.register("service2.land".to_string(), 8081, None);

	assert_eq!(registry.AllServices().len(), 2);
}

use super::super::Struct as ServiceRegistry;
