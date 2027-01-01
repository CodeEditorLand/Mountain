/// Mountain IPC method for a vanilla channel command.
pub fn Fn(Channel: &str, Command: &str) -> Option<String> {
	Prefix(Channel).map(|Prefix| format!("{}:{}", Prefix, Command))
}

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{Registry::Prefix::Fn as Prefix, StorageChannel},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
