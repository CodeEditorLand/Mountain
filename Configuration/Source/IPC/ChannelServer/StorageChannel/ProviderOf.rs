//! # LibraryMountain::IPC::ChannelServer::StorageChannel::ProviderOf: resolves the storage provider from the managed runtime

/// Resolves the storage provider from the managed runtime.
pub(in crate::IPC::ChannelServer::StorageChannel) fn Fn(
	Transport: &dyn RendererTransport,
) -> Result<std::sync::Arc<dyn Storage::Provider::StorageProviderTrait>, String>
{
	let ApplicationHandle =
		Transport.Application_Handle().ok_or_else(|| {
			"ApplicationRunTime not found in app state".to_string()
		})?;

	let RunTime: std::sync::Arc<ApplicationRunTime> = ApplicationHandle
		.try_state::<std::sync::Arc<ApplicationRunTime>>()
		.ok_or_else(|| "ApplicationRunTime not found in app state".to_string())?
		.inner()
		.clone();

	Ok(RunTime.Environment.Require())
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
