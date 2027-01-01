//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestAllServices: list all services
//!
//! ## Contract
//!
//! - `AllServices` returns every registered service exactly once in key order:
//!   the listed names are the registered names, sorted ascending, with no
//!   duplicates.
//! - An empty registry lists nothing.

/// Proves `AllServices` lists every registered service once in key order.
#[test]
fn Fn() {
	let registry = ServiceRegistry::new();

	assert!(registry.AllServices().is_empty());

	registry.register("service2.land".to_string(), 8081, None);

	registry.register("service1.land".to_string(), 8080, None);

	let Names: Vec<String> = registry
		.AllServices()
		.into_iter()
		.map(|Service| Service.name)
		.collect();

	assert_eq!(Names, vec!["service1.land", "service2.land"]);

	let mut Sorted = Names.clone();

	Sorted.sort();

	assert_eq!(Names, Sorted);

	Sorted.dedup();

	assert_eq!(Sorted.len(), Names.len());
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
