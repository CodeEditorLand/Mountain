//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance::Ratio: aggregate gzip ratio over every compressed IPC batch; `1.0` when nothing has been compressed yet

/// Aggregate gzip ratio over every compressed IPC batch; `1.0` when nothing
/// has been compressed yet.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn() -> f64
{
	crate::IPC::TauriIPCServer::Compression::CompressionRatio::Fn()
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, StatusReporterReporter},
		TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
