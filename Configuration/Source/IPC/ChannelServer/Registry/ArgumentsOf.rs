//! # LibraryMountain::IPC::ChannelServer::Registry::ArgumentsOf: converts a vanilla `arg` body into `mountain_ipc_invoke` arguments

/// Converts a vanilla `arg` body into `mountain_ipc_invoke` arguments.
pub(in crate::IPC::ChannelServer::Registry) fn Fn(Arg: &Value) -> Vec<Value> {
	match Arg {
		Value::Null => Vec::new(),

		Value::Array(Items) => Items.clone(),

		Other => vec![Other.clone()],
	}
}

use serde_json::Value;

use crate::{
	IPC::ChannelServer::StorageChannel,
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
