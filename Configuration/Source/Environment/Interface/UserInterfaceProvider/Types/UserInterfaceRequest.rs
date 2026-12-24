//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Types::UserInterfaceRequest: leaf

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
use uuid::Uuid;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
#[derive(Serialize, Clone)]
/// Wire envelope pairing a UI request id with its payload.
pub(in crate::Environment::Interface::UserInterfaceProvider) struct Struct<TPayload:Serialize + Clone> {
	/// UUID of this request.
	pub RequestIdentifier:String,

	/// Event payload sent with the request.
	pub Payload:TPayload,
}
