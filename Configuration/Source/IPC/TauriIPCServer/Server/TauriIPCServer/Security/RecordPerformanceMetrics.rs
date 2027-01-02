//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Security::RecordPerformanceMetrics: logs one performance record; no metrics are stored

impl ServerTauriIPCServer {
	/// Logs one performance record; no metrics are stored.
	pub async fn RecordPerformanceMetrics(
		&self,

		channel: String,

		duration: std::time::Duration,

		success: bool,
	) {
		// This would integrate with the PerformanceDashboard
		dev_log!(
			"ipc",
			"[TauriIPCServer] Performance recorded - Channel: {}, Duration: \
			 {:?}, Success: {}",
			channel,
			duration,
			success
		);
	}
}

use super::*;
