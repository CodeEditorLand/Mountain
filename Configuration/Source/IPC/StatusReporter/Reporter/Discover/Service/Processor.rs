//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service::Processor: processor share as a percentage

/// Processor share as a percentage. Same process-wide sample as `Memory`.
pub(in crate::IPC::StatusReporter::Reporter::Discover::Service) fn Fn(
	_Service: &str,
) -> f64 {
	crate::Environment::Utility::ProcessMetrics::CPUPercent::Fn()
}

use std::time::SystemTime;

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		Reporter::{
			Discover::Service::{
				Memory::Fn as Memory,
				Processor::Fn as Processor,
			},
			StatusReporterReporter,
		},
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
		ServiceMetrics::HealthServiceMetrics as ServiceMetrics,
		ServiceStatus::HealthServiceStatus as ServiceStatus,
	},
	dev_log,
};
