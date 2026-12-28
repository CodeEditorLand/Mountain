//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestOverwriteRegistration: overwrite registration
//!
//! ## Contract
//!
//! - `MUST` prove re-registering the same name replaces the port.

/// Proves a second registration overwrites the first.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.register("test.service.land".to_string(), 8080, None);

	registry.register("test.service.land".to_string(), 9090, None);

	assert_eq!(registry.lookup("test.service.land").unwrap().port, 9090);
}

use super::super::Struct as ServiceRegistry;
