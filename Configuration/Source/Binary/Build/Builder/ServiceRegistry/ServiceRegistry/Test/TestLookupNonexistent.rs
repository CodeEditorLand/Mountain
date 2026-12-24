//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestLookupNonexistent: unknown lookup
//!
//! ## Contract
//!
//! - `MUST` prove `lookup` returns `None` for an unregistered domain.

use super::super::Struct as ServiceRegistry;

/// Proves an unknown domain resolves to `None`.
#[test]
fn Fn() {
	assert!(
		ServiceRegistry::new().lookup("nonexistent.service.land").is_none()
	);
}
