//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::SendConnectionStatus: emits `vscode-ipc-status` with the connection flag

impl ServerTauriIPCServer {
	/// Emits `vscode-ipc-status` with the connection flag.
	pub(in crate::IPC::TauriIPCServer) async fn SendConnectionStatus(
		&self,

		connected: bool,
	) -> Result<(), String> {
		let status = ConnectionStatus { connected };

		M!(self.app_handle.emit("vscode-ipc-status", status)
			|> Context("Failed to emit connection status"))?;

		dev_log!(
			"ipc",
			"[TauriIPCServer] Connection status sent: {}",
			connected
		);

		Ok(())
	}
}

use super::*;
