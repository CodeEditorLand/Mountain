//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::CallKind: which request kind produced a `Begin::Call`

/// Which request kind produced a `Begin::Call`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerCallKind {
	/// `RequestType::Promise::Const` (`channel.call`).
	Promise,

	/// `RequestType::EventListen::Const` (`channel.listen`).
	EventListen,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;

use crate::IPC::ChannelServer::{
	Protocol::{
		self,
		Shape::{Frame::ShapeFrame as Frame, RequestType, ResponseType},
	},
	Registry,
	Server::{
		Begin::ServerBegin as Begin,
		CallKind::ServerCallKind as CallKind,
	},
	VQL,
};
