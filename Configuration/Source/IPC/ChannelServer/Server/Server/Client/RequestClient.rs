//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Client::RequestClient: encodes a server-initiated `Promise` request to a renderer channel

impl ServerServer {
	/// Encodes a server-initiated `Promise` request to a renderer channel.
	pub fn Request_Client(
		&mut self,

		Channel: &str,

		Command: &str,

		Arg: &Value,
	) -> (i64, Vec<u8>) {
		let ID = self.Next_Client_ID;

		self.Next_Client_ID += 1;

		(
			ID,
			Protocol::Encode::EncodeRequest::Fn(
				RequestType::Promise::Const,
				ID,
				Channel,
				Command,
				Arg,
			),
		)
	}
}

use super::*;
