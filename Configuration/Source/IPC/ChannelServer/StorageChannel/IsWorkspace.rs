//! # LibraryMountain::IPC::ChannelServer::StorageChannel::IsWorkspace: whether the request addresses workspace storage (`workspace` non-null)

/// Whether the request addresses workspace storage (`workspace` non-null).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg: &Value) -> bool {
	!Arg.get("workspace").is_none_or(Value::is_null)
}

use serde_json::Value;
