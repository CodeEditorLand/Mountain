//! # LibraryMountain::IPC::ChannelServer::StorageChannel::GlobalScope: provider scope flag for `Arg` (`true` = global, `false` = workspace)

/// Provider scope flag for `Arg` (`true` = global, `false` = workspace).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg: &Value) -> bool {
	!Is_Workspace(Arg)
}

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Manager;

use crate::{
	IPC::ChannelServer::StorageChannel::IsWorkspace::Fn as Is_Workspace,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
