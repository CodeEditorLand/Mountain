//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Lifecycle::Dispose: clears listeners, in-flight promises and pending client responses

impl ServerServer {
	/// Clears listeners, in-flight promises and pending client responses.
	pub fn Dispose(&mut self) {
		self.Listeners.clear();

		self.Active_Promises.clear();

		self.Client_Responses.clear();
	}
}

use super::*;
