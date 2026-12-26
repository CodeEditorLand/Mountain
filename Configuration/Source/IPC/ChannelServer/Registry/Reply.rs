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

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{
		Registry::{Published::Struct as Published, Reply::Struct as Reply},
		StorageChannel,
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::Trait as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
