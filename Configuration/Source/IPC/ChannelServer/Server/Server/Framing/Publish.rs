//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Framing::Publish: builds one `EventFire` frame per listener subscribed to `Channel.Event`

impl ServerServer {
	/// Builds one `EventFire` frame per listener subscribed to `Channel.Event`.
	pub fn Publish(
		&mut self,

		Channel: &str,

		Event: &str,

		Data: &Value,
	) -> Vec<Vec<u8>> {
		self.Listeners
			.iter()
			.filter(|(_, Listener)| {
				Listener.Channel == Channel && Listener.Event == Event
			})
			.map(|(ID, _)| Protocol::Encode::EncodeEventFire::Fn(*ID, Data))
			.collect()
	}
}

use super::*;
