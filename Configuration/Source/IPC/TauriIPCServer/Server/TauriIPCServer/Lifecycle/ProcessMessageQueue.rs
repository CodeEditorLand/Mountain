//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::ProcessMessageQueue: drains queued messages through `ProcessMessageQueue::Fn`

impl ServerTauriIPCServer {
	/// Drains queued messages through `ProcessMessageQueue::Fn`.
	pub(in crate::IPC::TauriIPCServer) async fn ProcessMessageQueue(&self) {
		crate::IPC::TauriIPCServer::ProcessMessageQueue::Fn(self).await
	}
}

use super::*;
