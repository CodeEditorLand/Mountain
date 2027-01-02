//! # LibraryMountain::IPC::ChannelServer::Registry::HasChannel: whether a vanilla channel is registered

/// Whether a vanilla channel is registered.
pub fn Fn(Channel: &str) -> bool { Prefix(Channel).is_some() }

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{Registry::Prefix::Fn as Prefix, StorageChannel},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
