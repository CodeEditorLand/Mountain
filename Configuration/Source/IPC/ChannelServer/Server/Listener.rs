//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Listener: one subscribed listener

/// One subscribed listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerListener {
	/// Channel name.
	pub Channel: String,

	/// Event name.
	pub Event: String,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;

use crate::IPC::ChannelServer::{
	Protocol::{
		self,
		Shape::{Frame::ShapeFrame as Frame, RequestType, ResponseType},
	},
	Registry,
	Server::Listener::ServerListener as Listener,
	VQL,
};
