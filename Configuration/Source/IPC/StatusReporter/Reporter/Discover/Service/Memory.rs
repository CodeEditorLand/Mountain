//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Memory: resident memory in megabytes

/// Resident memory in megabytes. All five core services are hosted in the
/// Mountain process, so the measured process RSS is the truthful figure.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	_Service: &str,
) -> f64 {
	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes::Fn()
}

use std::time::SystemTime;

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		Reporter::StatusReporterReporter,
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
		ServiceMetrics::HealthServiceMetrics as ServiceMetrics,
		ServiceStatus::HealthServiceStatus as ServiceStatus,
	},
	dev_log,
};
