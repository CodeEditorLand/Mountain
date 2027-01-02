//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Inspect::Context: stored client context, once the first frame arrived

impl ServerServer {
	/// Stored client context, once the first frame arrived.
	pub fn Context(&self) -> Option<&VQL::Model::Value::ModelValueEnum> {
		self.Context.as_ref()
	}
}

use super::*;
