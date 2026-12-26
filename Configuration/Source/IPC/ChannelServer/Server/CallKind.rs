/// Which request kind produced a `Begin::Call`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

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
		Shape::{Frame::Enum as Frame, RequestType, ResponseType},
	},
	Registry,
	Server::{Begin::Enum as Begin, CallKind::Enum as CallKind},
	VQL,
};
