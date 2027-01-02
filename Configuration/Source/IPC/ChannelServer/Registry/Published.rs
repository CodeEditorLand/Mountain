//! # LibraryMountain::IPC::ChannelServer::Registry::Published: one server-pushed channel event to publish after the reply

/// One server-pushed channel event to publish after the reply.
#[derive(Clone, Debug, PartialEq)]
pub struct RegistryPublished {
	/// Channel name (vanilla spelling).
	pub Channel: String,

	/// Event name (e.g. `onDidChangeStorage`).
	pub Event: String,

	/// Event payload.
	pub Data: Value,
}

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{
		Registry::Published::RegistryPublished as Published,
		StorageChannel,
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
