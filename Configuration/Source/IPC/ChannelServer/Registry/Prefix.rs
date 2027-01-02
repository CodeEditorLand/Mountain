//! # LibraryMountain::IPC::ChannelServer::Registry::Prefix: looks up the Mountain prefix for a vanilla channel

/// Looks up the Mountain prefix for a vanilla channel.
pub fn Fn(Channel: &str) -> Option<&'static str> {
	CHANNELS
		.binary_search_by(|Row| Row.0.cmp(Channel))
		.ok()
		.map(|Index| CHANNELS[Index].1)
}

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{
		Registry::Channels::Const as CHANNELS,
		StorageChannel,
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
