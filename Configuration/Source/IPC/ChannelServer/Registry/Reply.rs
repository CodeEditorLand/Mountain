
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Published::Struct as Published;

use crate::IPC::ChannelServer::Registry::Reply::Struct as Reply;


#[path = "Reply/Plain.rs"]
pub mod Plain;


/// Result of one channel call: the JSON reply plus events to publish.
#[derive(Clone, Debug, PartialEq)]
pub struct Struct {
	/// JSON reply returned to the caller.
	pub Value:Value,

	/// Server-pushed events to publish after the reply.
	pub Events:Vec<Published>,
}
