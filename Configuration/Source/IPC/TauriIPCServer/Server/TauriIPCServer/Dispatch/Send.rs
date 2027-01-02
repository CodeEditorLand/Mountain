//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Send: sends `data` on `channel`, queueing it while the connection is down

impl ServerTauriIPCServer {
	/// Sends `data` on `channel`, queueing it while the connection is down.
	///
	/// # Errors
	/// Returns a string error when the connection-status or queue lock is
	/// poisoned or the emit fails.
	pub async fn send(
		&self,

		channel: &str,

		data: serde_json::Value,
	) -> Result<(), String> {
		SendMessage::Fn(self, channel, data).await
	}
}

use super::*;
