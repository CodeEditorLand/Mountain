//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance::Processor: CPU share of the Mountain process, as a percentage

/// CPU share of the Mountain process, as a percentage.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn() -> f64
{
	crate::Environment::Utility::ProcessMetrics::CPUPercent::Fn()
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, StatusReporterReporter},
		TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
