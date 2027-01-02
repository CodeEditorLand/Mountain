//! # LibraryMountain::Environment::Transport::StorageProvider::Events::EmitStorageChanged: emits `sky://storage/changed` so the shell and the workbench can observe storage mutations

/// Emits `sky://storage/changed` so the shell and the workbench can observe
/// storage mutations. The payload always carries `scope`, `key`, `deleted`
/// and `value`; `value` is the unsealed value for a non-delete key update and
/// `null` for a delete or a whole-map replacement. Emission failures are
/// logged and never fail the write.
pub(crate) fn Fn(
	env: &MountainEnvironment,

	IsGlobalScope: bool,

	Key: Option<&str>,

	Deleted: bool,

	ChangedValue: Option<&Value>,
) {
	let Payload = json!({
		"deleted": Deleted,
		"key": Key,
		"scope": (if IsGlobalScope { "global" } else { "workspace" }),
		"value": (match Deleted {
			true => Value::Null,

			false => ChangedValue.cloned().unwrap_or(Value::Null),
		}),
	});

	match env
		.ApplicationHandle
		.emit::<Value>(SkyEvent::Enum::StorageChanged.AsStr(), Payload)
	{
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to emit storage changed: {}",
				Error
			);
		},
	}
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
use crate::dev_log;
