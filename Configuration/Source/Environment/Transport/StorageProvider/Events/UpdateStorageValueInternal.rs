//! # LibraryMountain::Environment::Transport::StorageProvider::Events::UpdateStorageValueInternal: leaf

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

use super::super::Constants::Limits::MaximumValueBytes::Const as MaximumValueBytes;
use super::super::Compression::EncodedSize::Fn as EncodedSize;
use super::super::Validation::ValidateStorageKey::Fn as ValidateStorageKey;
use super::super::Sealing::PrepareStoredValue::Fn as PrepareStoredValue;
use super::super::Migration::MigrateStorageMap::Fn as MigrateStorageMap;
use super::super::Quota::CheckSingleWriteQuota::Fn as CheckSingleWriteQuota;
use super::super::Debouncer::QueueStorageWrite::Fn as QueueStorageWrite;
use super::EmitStorageChanged::Fn as EmitStorageChanged;
use super::NotifyExtHostStorageValue::Fn as NotifyExtHostStorageValue;
/// Shared implementation of `UpdateStorageValue` and
/// `UpdateStorageValueWithExpiry`: validates, seals, compresses, checks the
/// scope and per-owner quotas, mutates the live map, queues one debounced
/// write and emits the change event.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Key:String,

	ValueToSet:Option<Value>,

	ExpiresAt:Option<u64>,
) -> Result<(), Error_Common::Enum> {
	let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

	// Per-key updates fire at every workbench state change (sidebar view
	// state, panel layout, editor tab order, telemetry opt-ins). Short-form +
	// long-form both emit under `storage-verbose` so the default log stays
	// clean; `Trace=storage-verbose` restores the original verbose tracing.
	if crate::IPC::DevLog::IsShort::Fn() {
		dev_log!("storage-verbose", "update {} {}", ScopeName, Key);
	} else {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Updating value in {} scope for key: {}",
			ScopeName,
			Key
		);
	}

	ValidateStorageKey(&Key)?;

	// If setting a value, validate it's not too large. `EncodedSize` measures
	// the encoded size without allocating the JSON string the value will be
	// serialized into again on flush.
	if let Some(ref Value) = ValueToSet {
		if EncodedSize(Value) > MaximumValueBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ValueToSet".into(),
				Reason:"Value size exceeds maximum allowed size of 10MB".into(),
			});
		}
	}

	let StorageMap = if IsGlobalScope {
		env.ApplicationState.Configuration.MementoGlobalStorage.clone()
	} else {
		env.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
	};

	if MigrateStorageMap(&StorageMap) {
		QueueStorageWrite(env, IsGlobalScope, StorageMap.clone());
	}

	let Deleted = ValueToSet.is_none();

	// Seal sensitive values before they enter the map so the in-memory map
	// and the persisted file hold the same at-rest form. `ValueToSet` stays
	// available so the change event can carry the unsealed value.
	let StoredValue = match ValueToSet.as_ref() {
		Some(Value) => Some(PrepareStoredValue(&Key, Value, ExpiresAt).await),

		None => None,
	};

	CheckSingleWriteQuota(
		&StorageMap,
		&Key,
		StoredValue.as_ref(),
		"ValueToSet",
	)?;

	// Perform the in-memory update. The debouncer takes the map handle and
	// snapshots it when the timer fires.
	match StoredValue {
		Some(Value) => {
			let _ = StorageMap.insert(Key.clone(), Value);
		},

		None => {
			StorageMap.remove(&Key);
		},
	}

	QueueStorageWrite(env, IsGlobalScope, StorageMap);

	EmitStorageChanged(
		env,
		IsGlobalScope,
		Some(Key.as_str()),
		Deleted,
		if Deleted { None } else { ValueToSet.as_ref() },
	);

	if IsGlobalScope && !Deleted {
		NotifyExtHostStorageValue(env, Key.as_str(), ValueToSet.as_ref()).await;
	}

	Ok(())
}
