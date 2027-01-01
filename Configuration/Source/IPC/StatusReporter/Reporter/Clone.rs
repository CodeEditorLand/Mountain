//! # LibraryMountain::IPC::StatusReporter::Reporter::Clone: shared handle clone
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Struct`: returns a second handle whose `Arc`-backed fields
//!   point at the same shared state and whose `start_time` is copied.
//! - `MUST` preserve shared-state identity across the clone (mechanism:
//!   `Arc::clone` for every shared field and a copy of the start millis).
//!
//! ## Limits
//!
//! - Not a deep copy: mutations through one handle are visible through the
//!   other; only the `Struct` shell itself is new.

/// Returns a second handle over the same shared reporter state.
pub(crate) fn Fn(Reporter: &StatusReporterReporter) -> StatusReporterReporter {
	StatusReporterReporter {
		discovered_services: Reporter.discovered_services.clone(),

		error_count: Reporter.error_count.clone(),

		health_monitor: Reporter.health_monitor.clone(),

		ipc_server: Reporter.ipc_server.clone(),

		performance_metrics: Reporter.performance_metrics.clone(),

		runtime: Reporter.runtime.clone(),

		service_registry: Reporter.service_registry.clone(),

		start_time: Reporter.start_time,

		status_history: Reporter.status_history.clone(),
	}
}

use super::StatusReporterReporter;
