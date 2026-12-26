/// Estimated calls per second (fixed per-service estimate; no per-service
/// throughput counter exists yet).
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service:&str,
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
		Reporter::Struct,
		ServiceInfo::Struct as ServiceInfo,
		ServiceMetrics::Struct as ServiceMetrics,
		ServiceStatus::Enum as ServiceStatus,
	},
	dev_log,
};
