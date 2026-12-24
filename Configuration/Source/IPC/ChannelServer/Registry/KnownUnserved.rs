
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;


/// Channels the vanilla workbench requests that Mountain does not serve and
/// that are not renderer-registered; empty now that `webview` and
/// `profileStorageListener` are served.
pub const Const:&[(&str, &str)] = &[];
