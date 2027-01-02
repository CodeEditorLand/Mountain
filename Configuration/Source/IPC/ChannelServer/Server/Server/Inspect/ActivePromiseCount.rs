//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Inspect::ActivePromiseCount: number of in-flight `Promise` requests

impl ServerServer {
	/// Number of in-flight `Promise` requests.
	pub fn Active_Promise_Count(&self) -> usize { self.Active_Promises.len() }
}

use super::*;
