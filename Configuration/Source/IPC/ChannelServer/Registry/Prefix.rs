

/// Looks up the Mountain prefix for a vanilla channel.
pub fn Fn(Channel:&str) -> Option<&'static str> {
	CHANNELS
		.binary_search_by(|Row| Row.0.cmp(Channel))
		.ok()
		.map(|Index| CHANNELS[Index].1)
}

use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Channels::Const as CHANNELS;
