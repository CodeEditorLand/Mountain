//! # LibraryMountain::IPC::ChannelServer::StorageChannel::IsWorkspace: whether the request addresses workspace storage (`workspace` non-null)

/// Whether the request addresses workspace storage (`workspace` non-null).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg: &Value) -> bool {
	!Arg.get("workspace").is_none_or(Value::is_null)
}

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Manager;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
