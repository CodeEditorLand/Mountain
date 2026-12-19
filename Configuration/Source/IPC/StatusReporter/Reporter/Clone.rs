//! # Mountain::IPC::StatusReporter::Reporter::Clone
//!
//! ## What this is
//!
//! Second handle over the same shared state for the periodic loops running on
//! their own task: clones every reporter field.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure clone.

use super::Struct;

pub(crate) fn Fn(Reporter:&Struct) -> Struct {
	Struct {
		discovered_services:Reporter.discovered_services.clone(),

		error_count:Reporter.error_count.clone(),

		health_monitor:Reporter.health_monitor.clone(),

		ipc_server:Reporter.ipc_server.clone(),

		performance_metrics:Reporter.performance_metrics.clone(),

		runtime:Reporter.runtime.clone(),

		service_registry:Reporter.service_registry.clone(),

		start_time:Reporter.start_time,

		status_history:Reporter.status_history.clone(),
	}
}
