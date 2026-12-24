

/// Provider scope flag for `Arg` (`true` = global, `false` = workspace).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg:&Value) -> bool { !Is_Workspace(Arg) }

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::Manager;


use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Transport::RendererAdapter::{
		Operations::DispatchRendererMethod,
		Contract::RendererTransport::Trait as RendererTransport,
	},
};

use crate::IPC::ChannelServer::StorageChannel::IsWorkspace::Fn as Is_Workspace;
