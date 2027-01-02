//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Now: milliseconds since the Unix epoch, as the report fields carry it

/// Milliseconds since the Unix epoch, as the report fields carry it.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn() -> u64 {
	Hosted::Time::Now_Millis::Fn()
}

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
