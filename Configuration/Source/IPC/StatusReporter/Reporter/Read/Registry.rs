//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Registry: service registry
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<ServiceRegistry, String>`: awaits the registry read
//!   lock and returns a copy of the `ServiceRegistry::HealthServiceRegistryRow`
//!   that `Reporter::Discover::Service` last wrote.
//!
//! ## Limits
//!
//! - The caller receives a clone, not a live read guard; a later discovery pass
//!   is not reflected in the copy.
//! - Always returns `Ok`; the `Result` matches the shared reader shape.

/// Returns a copy of the discovered-service registry.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the shared reader shape.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<ServiceRegistry, String> {
	let Registry = Reporter.service_registry.read().await;

	Ok(Registry.clone())
}

use crate::IPC::StatusReporter::{
	Health::ServiceRegistry::HealthServiceRegistryRow as ServiceRegistry,
	Reporter::StatusReporterReporter,
};
