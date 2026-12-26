/// Estimated failed-call percentage (fixed per-service estimate; no
/// per-service error counter exists yet).
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service:&str,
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
		Reporter::Struct,
		ServiceInfo::Struct as ServiceInfo,
		ServiceMetrics::Struct as ServiceMetrics,
		ServiceStatus::Enum as ServiceStatus,
	},
	dev_log,
};
