//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Framing::FinishPromise: encodes the reply frame for a finished `Promise` request

impl ServerServer {
	/// Encodes the reply frame for a finished `Promise` request.
	pub fn Finish_Promise(
		&mut self,

		ID: i64,

		Result: Result<Value, String>,
	) -> Vec<u8> {
		self.Active_Promises.remove(&ID);

		match Result {
			Ok(Value) => Protocol::Encode::EncodePromiseSuccess::Fn(ID, &Value),

			Err(Message) => {
				Protocol::Encode::EncodePromiseError::Fn(
					ID,
					match Message.starts_with("Unknown channel") {
						true => "Unknown channel",

						false => "Error",
					},
					&Message,
				)
			},
		}
	}
}

use super::*;
