
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Prefix::Fn as Prefix;


/// Whether a vanilla channel is registered.
pub fn Fn(Channel:&str) -> bool { Prefix(Channel).is_some() }
