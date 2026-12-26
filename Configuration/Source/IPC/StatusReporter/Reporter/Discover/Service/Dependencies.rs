/// Services this service needs before it can start.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service:&str,
) -> Vec<String> {

	match Service {
		"ExtensionHostService" => vec!["ConfigurationService".to_string()],

		"FileService" => vec!["StorageService".to_string()],

		"StorageService" => vec!["ConfigurationService".to_string()],

		_ => Vec::new(),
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
