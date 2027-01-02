//! # LibraryMountain::IPC::ChannelServer::StorageChannel::GlobalScope: provider scope flag for `Arg` (`true` = global, `false` = workspace)

/// Provider scope flag for `Arg` (`true` = global, `false` = workspace).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg: &Value) -> bool {
	!Is_Workspace(Arg)
}

use serde_json::Value;

use crate::IPC::ChannelServer::StorageChannel::IsWorkspace::Fn as Is_Workspace;
