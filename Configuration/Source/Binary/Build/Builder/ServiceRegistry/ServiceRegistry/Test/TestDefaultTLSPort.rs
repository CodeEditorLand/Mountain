//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestDefaultTLSPort: default TLS port
//!
//! ## Contract
//!
//! - `MUST` prove a TLS registration without an explicit TLS port resolves
//!   `GetPort` to `port + 1000`.

/// Proves the default TLS port fallback is `port + 1000`.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.RegisterWithOptions(
		"secure.service.land".to_string(),

		8080,

		None, // Use default TLS port (8080 + 1000 = 9080)

		true,

		None,
	);

	let service = registry.lookup("secure.service.land").unwrap();

	assert_eq!(service.tls_port, None); // Explicitly None

	assert_eq!(service.GetPort(), 9080); // But GetPort() returns default
}

use super::super::Struct as ServiceRegistry;
