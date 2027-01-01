//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::Scheme: scheme initialization
//!
//! ## Contract
//!
//! - `Fn()`: idempotently initializes the custom-scheme process state: calls
//!   `Cache::InitCache::Fn()` to allocate the static-asset cache map when it is
//!   still unset, and installs an empty default `ServiceRegistry` through
//!   `Registry::InitServiceRegistry::Fn` only when
//!   `Registry::GetServiceRegistry::Fn()` reports none. An already-installed
//!   registry is left untouched so setup-registered services survive.
//!
//! ## Limits
//!
//! - A poisoned registry lock is not repaired: the read probe reports `None`
//!   and the write logs and leaves the previous value untouched.
//! - Does not register any `land://` domain; `Setup` owns domain registration.

/// Initializes the scheme handler's process-wide cache and default registry.
#[inline]
pub fn Fn() {

	crate::Binary::Build::Builder::Scheme::Cache::InitCache::Fn();

	if crate::Binary::Build::Builder::Scheme::Registry::GetServiceRegistry::Fn()
		.is_none()

	{
		crate::Binary::Build::Builder::Scheme::Registry::InitServiceRegistry::Fn(
			crate::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry::new(),
		);
	}
}
