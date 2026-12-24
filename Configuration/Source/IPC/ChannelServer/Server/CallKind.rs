
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;


use crate::IPC::ChannelServer::{
	Protocol::{self, Shape::{Frame::Enum as Frame, RequestType, ResponseType}},
	Registry,
	VQL,
};

use crate::IPC::ChannelServer::Server::Begin::Enum as Begin;

use crate::IPC::ChannelServer::Server::CallKind::Enum as CallKind;



/// Which request kind produced a `Begin::Call`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// `RequestType::Promise::Const` (`channel.call`).
	Promise,

	/// `RequestType::EventListen::Const` (`channel.listen`).
	EventListen,
}
