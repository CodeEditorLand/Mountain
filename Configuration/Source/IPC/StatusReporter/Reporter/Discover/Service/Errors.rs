//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Errors: estimated failed-call percentage (fixed per-service estimate; no per-service error counter exists yet)

/// Estimated failed-call percentage (fixed per-service estimate; no
/// per-service error counter exists yet).
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service: &str,
) -> f64 {
	match Service {
		"EditorService" => 0.1,

		"ExtensionHostService" => 2.5,

		"ConfigurationService" => 0.5,

		"FileService" => 1.2,

		"StorageService" => 0.8,

		_ => 5.0,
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
