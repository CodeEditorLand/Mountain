//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test::TestDefaultTLSPort: default TLS port
//!
//! ## Contract
//!
//! - A TLS registration without an explicit TLS port keeps `tls_port = None`
//!   and derives the effective port as `port + 1000`; a plain-HTTP
//!   registration derives the HTTP port unchanged.

/// Proves the TLS port fallback is `port + 1000` while HTTP keeps its port.
#[test]
fn Fn() {

	let registry = ServiceRegistry::new();

	registry.RegisterWithOptions(
		"secure.service.land".to_string(),

		8080,

		None,

		true,

		None,
	);

	registry.register("plain.service.land".to_string(), 8080, None);

	let service = registry.lookup("secure.service.land").unwrap();

	assert_eq!(service.tls_port, None);

	assert_eq!(service.GetPort(), service.port + 1000);

	let plain = registry.lookup("plain.service.land").unwrap();

	assert_eq!(plain.GetPort(), plain.port);

	assert!(!registry.UsesTLS("plain.service.land"));

	assert!(registry.UsesTLS("secure.service.land"));
}

use super::super::ServiceRegistryServiceRegistry as ServiceRegistry;
