

/// Milliseconds since the Unix epoch, as the report fields carry it.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn() -> u64 {
	M!(SystemTime::now()
		.duration_since(SystemTime::UNIX_EPOCH)
		|> Map(|Each| Each.as_millis() as u64)
		|> Default)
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
