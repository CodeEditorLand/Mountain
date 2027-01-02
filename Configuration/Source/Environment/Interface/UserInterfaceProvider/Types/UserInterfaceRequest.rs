//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Types::UserInterfaceRequest: wire envelope pairing a UI request id with its payload

#[derive(Serialize, Clone)]
/// Wire envelope pairing a UI request id with its payload.
pub(crate) struct TypesUserInterfaceRequest<TPayload: Serialize + Clone> {
	/// UUID of this request.
	pub RequestIdentifier: String,

	/// Typed origin stamp (`Common::IPC::Origin::Origin::AsStr`).
	pub Origin: &'static str,

	/// Event payload sent with the request.
	pub Payload: TPayload,
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
