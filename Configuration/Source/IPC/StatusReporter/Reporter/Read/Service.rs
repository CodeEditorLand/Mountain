//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Service: one service
//!
//! ## Contract
//!
//! - `Fn(&Struct, &str) -> Result<Option<ServiceInfo>, String>`: looks up one
//!   `ServiceInfo::HealthServiceInfoRow` by name in `service_registry` and
//!   returns a copy, or `None` when discovery has not recorded that name.
//!
//! ## Limits
//!
//! - The caller receives a clone, not a live read guard; a later discovery pass
//!   is not reflected in the copy.
//! - Always returns `Ok`; the `Result` matches the shared reader shape.

/// Returns a copy of one discovered service record by name.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the shared reader shape.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,

	ServiceName: &str,
) -> Result<Option<ServiceInfo>, String> {
	let Registry = Reporter.service_registry.read().await;

	Ok(Registry.services.get(ServiceName).cloned())
}

use crate::IPC::StatusReporter::{
	Health::ServiceInfo::HealthServiceInfoRow as ServiceInfo,
	Reporter::StatusReporterReporter,
};
