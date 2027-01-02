//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Response: estimated response time in milliseconds (fixed per-service estimate; the reporter carries no per-service timing yet)

/// Estimated response time in milliseconds (fixed per-service estimate; the
/// reporter carries no per-service timing yet).
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service: &str,
) -> f64 {
	match Service {
		"EditorService" => 5.0,

		"ExtensionHostService" => 15.0,

		"ConfigurationService" => 2.0,

		"FileService" => 8.0,

		"StorageService" => 3.0,

		_ => 10.0,
	}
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
