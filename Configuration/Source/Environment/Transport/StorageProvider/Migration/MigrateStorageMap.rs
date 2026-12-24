//! # LibraryMountain::Environment::Transport::StorageProvider::Migration::MigrateStorageMap: leaf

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

use super::super::Constants::Envelope::CurrentSchemaVersion::Const as CurrentSchemaVersion;
use super::super::Constants::Envelope::SchemaVersionField::Const as SchemaVersionField;
use super::super::Validation::IsReservedKey::Fn as IsReservedKey;
use super::super::Compression::CompressStoredValue::Fn as CompressStoredValue;
/// Migrates `Map` in place to `CurrentSchemaVersion`. Returns whether the map
/// changed (so the caller can queue a write). Version 0/1 maps gain the
/// version marker and large plain values are compressed.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Map:&BBTreeMap<String, Value>) -> bool {
	let Current = Map
		.read(SchemaVersionField, |_, Value| Value.as_u64())
		.flatten()
		.unwrap_or(0);

	if Current >= CurrentSchemaVersion {
		return false;
	}

	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		if !IsReservedKey(Key) {
			Keys.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		let Stored = Map.read(Key.as_str(), |_, Value| Value.clone());

		if let Some(Stored) = Stored {
			let Migrated = CompressStoredValue(&Stored);

			if Migrated != Stored {
				let _ = Map.insert(Key, Migrated);
			}
		}
	}

	let _ =
		Map.insert(SchemaVersionField.to_string(), json!(CurrentSchemaVersion));

	true
}
