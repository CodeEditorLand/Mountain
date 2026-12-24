
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;


use crate::IPC::ChannelServer::{
	Protocol::{self, Shape::{Frame::Enum as Frame, RequestType, ResponseType}},
	Registry,
	VQL,
};

use crate::IPC::ChannelServer::Server::Listener::Struct as Listener;



/// One subscribed listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Channel name.
	pub Channel:String,

	/// Event name.
	pub Event:String,
}
