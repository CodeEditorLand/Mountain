//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Inspect::ListenerCount: number of active event listeners

impl ServerServer {
	/// Number of active event listeners.
	pub fn Listener_Count(&self) -> usize { self.Listeners.len() }
}

use super::*;
