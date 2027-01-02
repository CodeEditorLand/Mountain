//! # LibraryMountain::Environment::Transport::StorageProvider::Events::NotifyExtHostStorageValue: sends `ExtHostStorage$acceptValue` to Cocoon for a watched shared extension id so its memento mirror fires `onDidChangeStorage`

/// Sends `ExtHostStorage$acceptValue` to Cocoon for a watched shared extension
/// id update so the extension host's memento mirror fires `onDidChangeStorage`
/// for that extension id. Ordinary workbench storage keys are never broadcast.
/// The raw `value` is the JSON text of the changed memento map. Send failures
/// are logged and never fail the write.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	Key: &str,

	ChangedValue: Option<&Value>,
) {
	if Key.is_empty() {
		return;
	}

	if !WatchExtensionStorage::Contains(
		WatchExtensionStorage::DefaultSideCarIdentifier,
		Key,
	) {
		return;
	}

	let Some(Value) = ChangedValue else {
		return;
	};

	M!(Vine::Client::Dispatch::SendNotification::Fn(
		WatchExtensionStorage::DefaultSideCarIdentifier.to_string(),

		"ExtHostStorage$acceptValue".to_string(),

		json!({
			"key": Key,
			"shared": true,
			"value": (match Value {
			Value::String(Text) => Text.clone(),

			_ => Value.to_string(),
		}),
		}),
	)
	.await |> Best_Effort(|Error| dev_log!(
			"storage",

			"warn: [StorageProvider] ExtHostStorage$acceptValue failed: {:?}",

			Error
		)));
}

use std::{
	io::{Read, Write},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{
	Environment::Transport::StorageProvider::WatchExtensionStorage,
	dev_log,
};
