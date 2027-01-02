//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance::Memory: resident memory of the Mountain process, in megabytes

/// Resident memory of the Mountain process, in megabytes.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn() -> f64
{
	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes::Fn()
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, StatusReporterReporter},
		TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
