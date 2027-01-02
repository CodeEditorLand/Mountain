//! # LibraryMountain::IPC::ChannelServer::Server::CallKind: which request kind produced a `Begin::Call`

/// Which request kind produced a `Begin::Call`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerCallKind {
	/// `RequestType::Promise::Const` (`channel.call`).
	Promise,

	/// `RequestType::EventListen::Const` (`channel.listen`).
	EventListen,
}
