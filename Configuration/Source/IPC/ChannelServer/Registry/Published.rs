
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Published::Struct as Published;



/// One server-pushed channel event to publish after the reply.
#[derive(Clone, Debug, PartialEq)]
pub struct Struct {
	/// Channel name (vanilla spelling).
	pub Channel:String,

	/// Event name (e.g. `onDidChangeStorage`).
	pub Event:String,

	/// Event payload.
	pub Data:Value,
}
