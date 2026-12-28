/// Extracts the required string `key` from `Arg`.
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(
	Arg:&Value,
) -> Result<String, String> {

	Arg.get("key")
		.ok_or_else(|| "Missing storage key".to_string())?
		.as_str()
		.map(str::to_string)
		.ok_or_else(|| "Storage key must be a string".to_string())
}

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
		Contract::RendererTransport::Trait as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
