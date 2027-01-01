//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ImplDefault: default registry
//!
//! ## Contract
//!
//! - `Default for Struct`: delegates to `new()` (empty, HTTP-only).
//!
//! ## Limits
//!
//! - None.

impl Default for ServiceRegistryServiceRegistry {

	fn default() -> Self { Self::new() }
}

use super::ServiceRegistryServiceRegistry;
