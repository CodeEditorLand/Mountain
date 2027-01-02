//! # LibraryMountain::IPC::ChannelServer::StorageChannel::Outcome: result of one storage channel call: the JSON reply plus the change list for `onDidChangeStorage` publication

/// Result of one storage channel call: the JSON reply plus the change list
/// for `onDidChangeStorage` publication.
#[derive(Clone, Debug, Default)]
pub struct StorageChannelOutcomeRow {
	/// Reply value returned to the caller.
	pub Value: Value,

	/// Storage changes: `(key, Some(value))` written, `(key, None)` deleted.
	pub Changes: Vec<(String, Option<Value>)>,
}

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Manager;

use crate::{
	IPC::ChannelServer::StorageChannel::Outcome::StorageChannelOutcomeRow as Outcome,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
