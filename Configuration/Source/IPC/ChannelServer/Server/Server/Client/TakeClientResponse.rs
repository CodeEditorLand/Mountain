//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Client::TakeClientResponse: takes the answer to a server-initiated request, once it arrived

impl ServerServer {
	/// Takes the answer to a server-initiated request, once it arrived.
	pub fn Take_Client_Response(
		&mut self,

		ID: i64,
	) -> Option<Result<Value, String>> {
		self.Client_Responses.remove(&ID)
	}
}

use super::*;
