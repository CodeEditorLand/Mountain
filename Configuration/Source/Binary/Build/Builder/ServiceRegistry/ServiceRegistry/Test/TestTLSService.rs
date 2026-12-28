//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestTLSService: TLS registration
//!
//! ## Contract
//!
//! - `MUST` prove a TLS registration stores the TLS port and `GetPort` returns
//!   it.

/// Proves a TLS service resolves its effective port to the TLS port.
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

	assert_eq!(service.use_tls, true);

	assert_eq!(service.GetPort(), 8443);
}

use super::super::Struct as ServiceRegistry;
