

/// Whether the request addresses workspace storage (`workspace` non-null).
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(Arg:&Value) -> bool {
	!Arg.get("workspace").is_none_or(Value::is_null)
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
		Operations::DispatchRendererMethod,
		Contract::RendererTransport::Trait as RendererTransport,
	},
};
