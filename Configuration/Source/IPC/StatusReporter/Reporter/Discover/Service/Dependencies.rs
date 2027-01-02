//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Dependencies: services this service needs before it can start

/// Services this service needs before it can start.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	Service: &str,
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
		Reporter::StatusReporterReporter,
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
		ServiceMetrics::HealthServiceMetrics as ServiceMetrics,
		ServiceStatus::HealthServiceStatus as ServiceStatus,
	},
	dev_log,
};
