
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;


use crate::IPC::ChannelServer::{
	Protocol::{self, Shape::{Frame::Enum as Frame, RequestType, ResponseType}},
	Registry,
	VQL,
};

use crate::IPC::ChannelServer::Server::CallKind::Enum as CallKind;

use crate::IPC::ChannelServer::Server::Begin::Enum as Begin;



/// What `Begin` wants the caller to do next.
#[derive(Clone, Debug, PartialEq)]
pub enum Enum {
	/// Reply to the renderer with these exact frame bytes.
	Reply(Vec<u8>),

	/// Run the handler for `Channel`/`Command` and finish with the matching
	/// `Finish_*` call.
	Call {
		/// Request id from the client.
		ID:i64,

		/// Promise or EventListen.
		Kind:CallKind,

		/// Vanilla channel name.
		Channel:String,

		/// Command (Promise) or event name (EventListen).
		Command:String,

		/// Decoded JSON argument.
		Arg:Value,
	},

	/// Nothing to send back (cancel/dispose, client response).
	None,
}
