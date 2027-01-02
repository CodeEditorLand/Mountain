//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Begin: what `Begin` wants the caller to do next

/// What `Begin` wants the caller to do next.
#[derive(Clone, Debug, PartialEq)]
pub enum ServerBegin {
	/// Reply to the renderer with these exact frame bytes.
	Reply(Vec<u8>),

	/// Run the handler for `Channel`/`Command` and finish with the matching
	/// `Finish_*` call.
	Call {
		/// Request id from the client.
		ID: i64,

		/// Promise or EventListen.
		Kind: CallKind,

		/// Vanilla channel name.
		Channel: String,

		/// Command (Promise) or event name (EventListen).
		Command: String,

		/// Decoded JSON argument.
		Arg: Value,
	},

	/// Nothing to send back (cancel/dispose, client response).
	None,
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
