//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Framing::FinishEventListen: registers an `EventListen` listener or refuses an unknown channel

impl ServerServer {
	/// Registers an `EventListen` listener or refuses an unknown channel.
	pub fn Finish_EventListen(
		&mut self,

		ID: i64,

		Channel: &str,

		Event: &str,
	) -> Option<Vec<u8>> {
		if !Registry::HasChannel::Fn(Channel) {
			return Some(Protocol::Encode::EncodePromiseError::Fn(
				ID,
				"Unknown channel",
				&format!("Channel name '{}' is not registered", Channel),
			));
		}

		self.Listeners.insert(
			ID,
			Listener { Channel: Channel.to_string(), Event: Event.to_string() },
		);

		None
	}
}

use super::*;
