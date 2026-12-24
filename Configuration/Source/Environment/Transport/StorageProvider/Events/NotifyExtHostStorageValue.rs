//! # LibraryMountain::Environment::Transport::StorageProvider::Events::NotifyExtHostStorageValue: leaf

use std::{
	collections::{HashMap, HashSet},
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
use bbtree::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::Trait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
/// Sends `ExtHostStorage$acceptValue` to Cocoon for a global-scope key update
/// so the extension host's memento mirror fires `onDidChangeStorage` for the
/// extension id stored under `Key`. The raw `value` is the JSON text of the
/// changed memento map. Send failures are logged and never fail the write.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(
	env:&MountainEnvironment,

	Key:&str,

	ChangedValue:Option<&Value>,
) {
	if Key.is_empty() {
		return;
	}

	let Some(Value) = ChangedValue else {
		return;
	};

	let RawState = match Value {
		Value::String(Text) => Text.clone(),

		_ => Value.to_string(),
	};

	let Payload = json!({
		"key": Key,
		"shared": true,
		"value": RawState,
	});

	if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostStorage$acceptValue".to_string(),
		Payload,
	)
	.await
	{
		dev_log!(
			"storage",
			"warn: [StorageProvider] ExtHostStorage$acceptValue failed: {:?}",
			Error
		);
	}
}
