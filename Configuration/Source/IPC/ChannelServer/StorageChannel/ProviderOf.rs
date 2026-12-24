

/// Resolves the storage provider from the managed runtime.
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(
	Transport:&dyn RendererTransport,
) -> Result<std::sync::Arc<dyn Storage::Provider::Trait>, String> {
	let ApplicationHandle =
		Transport.Application_Handle().ok_or_else(|| {
			"ApplicationRunTime not found in app state".to_string()
		})?;

	let RunTime:std::sync::Arc<ApplicationRunTime> = ApplicationHandle
		.try_state::<std::sync::Arc<ApplicationRunTime>>()
		.ok_or_else(|| "ApplicationRunTime not found in app state".to_string())?
		.inner()
		.clone();

	Ok(RunTime.Environment.Require())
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
