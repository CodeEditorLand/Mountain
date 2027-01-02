//! # LibraryMountain::IPC::ChannelServer::StorageChannel::KeyOf: extracts the required string `key` from `Arg`

/// Extracts the required string `key` from `Arg`.
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(
	Arg: &Value,
) -> Result<String, String> {
	Arg.get("key")
		.ok_or_else(|| "Missing storage key".to_string())?
		.as_str()
		.map(str::to_string)
		.ok_or_else(|| "Storage key must be a string".to_string())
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
