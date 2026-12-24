


/// Result of one storage channel call: the JSON reply plus the change list
/// for `onDidChangeStorage` publication.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Reply value returned to the caller.
	pub Value:Value,

	/// Storage changes: `(key, Some(value))` written, `(key, None)` deleted.
	pub Changes:Vec<(String, Option<Value>)>,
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

use crate::IPC::ChannelServer::StorageChannel::Outcome::Struct as Outcome;
