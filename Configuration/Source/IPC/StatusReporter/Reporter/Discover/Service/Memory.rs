


/// Resident memory in megabytes. All five core services are hosted in the
/// Mountain process, so the measured process RSS is the truthful figure.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(_Service:&str) -> f64 {
	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes::Fn()
}

use std::time::SystemTime;


use tauri::Emitter;


use crate::{
	IPC::StatusReporter::{
		Reporter::Struct,
		ServiceInfo::Struct as ServiceInfo,
		ServiceMetrics::Struct as ServiceMetrics,
		ServiceStatus::Enum as ServiceStatus,
	},
	dev_log,
};
