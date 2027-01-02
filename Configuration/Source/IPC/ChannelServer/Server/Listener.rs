//! # LibraryMountain::IPC::ChannelServer::Server::Listener: one subscribed listener

/// One subscribed listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerListener {
	/// Channel name.
	pub Channel: String,

	/// Event name.
	pub Event: String,
}
