//! Second handle over the same shared state, for the periodic loops that run
//! on their own task. Body of `StatusReporter::Reporter::Clone`.

use super::Struct;

pub(crate) fn Fn(Reporter:&Struct) -> Struct {
	Struct {
		runtime:Reporter.runtime.clone(),

		ipc_server:Reporter.ipc_server.clone(),

		status_history:Reporter.status_history.clone(),

		start_time:Reporter.start_time,

		error_count:Reporter.error_count.clone(),

		performance_metrics:Reporter.performance_metrics.clone(),

		health_monitor:Reporter.health_monitor.clone(),

		service_registry:Reporter.service_registry.clone(),

		discovered_services:Reporter.discovered_services.clone(),
	}
}
