//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestLookupNonexistent: unknown lookup
//!
//! ## Contract
//!
//! - `MUST` prove `lookup` returns `None` for an unregistered domain.

/// Proves an unknown domain resolves to `None`.
#[test]
fn Fn() {

	assert!(
		ServiceRegistry::new().lookup("nonexistent.service.land").is_none()
	);
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
