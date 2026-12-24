
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Prefix::Fn as Prefix;


/// Mountain IPC method for a vanilla channel command.
pub fn Fn(Channel:&str, Command:&str) -> Option<String> {
	Prefix(Channel).map(|Prefix| format!("{}:{}", Prefix, Command))
}
