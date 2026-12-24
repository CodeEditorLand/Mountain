

/// Converts a vanilla `arg` body into `mountain_ipc_invoke` arguments.
pub(in crate::IPC::ChannelServer::Registry) fn Fn(Arg:&Value) -> Vec<Value> {
	match Arg {
		Value::Null => Vec::new(),

		Value::Array(Items) => Items.clone(),

		Other => vec![Other.clone()],
	}
}

use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;
