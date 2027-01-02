//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance::Utilization: share of the pool's connection slots in use

/// Share of the pool's connection slots in use.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn(
	Stats: &ConnectionStats,
) -> f64 {
	if Stats.total_connections == 0 {
		return 0.0;
	}

	Stats.total_connections as f64 / Stats.max_connections as f64
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, StatusReporterReporter},
		TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
