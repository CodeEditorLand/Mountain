//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::EmitMessage: emits `vscode-ipc-Message` with `Message`

impl ServerTauriIPCServer {
	/// Emits `vscode-ipc-Message` with `Message`.
	pub(in crate::IPC::TauriIPCServer) async fn EmitMessage(
		&self,

		Message: &TauriIPCMessage,
	) -> Result<(), String> {
		M!(self.app_handle.emit("vscode-ipc-Message", Message)
			|> Context("Failed to emit Message"))?;

		dev_log!(
			"ipc",
			"[TauriIPCServer] Message emitted on channel: {}",
			Message.channel
		);

		Ok(())
	}
}

use super::*;
