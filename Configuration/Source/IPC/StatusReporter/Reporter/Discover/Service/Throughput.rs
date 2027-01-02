//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Throughput: estimated calls per second (fixed per-service estimate; no per-service throughput counter exists yet)

/// Estimated calls per second (fixed per-service estimate; no per-service
/// throughput counter exists yet).
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service: &str,
) -> f64 {
	match Service {
		"EditorService" => 1000.0,

		"ExtensionHostService" => 500.0,

		"ConfigurationService" => 2000.0,

		"FileService" => 800.0,

		"StorageService" => 1500.0,

		_ => 100.0,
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
