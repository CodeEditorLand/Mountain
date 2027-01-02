//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::ReplaceStorageMap: replaces every entry of `Map` with the non-reserved entries of `Data` and writes the current schema marker

/// Replaces every entry of `Map` with the non-reserved entries of `Data` and
/// writes the current schema marker.
pub(crate) fn Fn(
	Map: &bbtree::BBTreeMap<String, Value>,

	Data: &BBTreeMap<String, Value>,
) {
	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		Map.remove(&Key);
	}

	for (Key, Value) in Data {
		if !IsReservedKey(Key) {
			let _ = Map.insert(Key.clone(), Value.clone());
		}
	}

	let _ =
		Map.insert(SchemaVersionField.to_string(), json!(CurrentSchemaVersion));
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
use bbtree::unsync::BBTreeMap;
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

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Constants::Envelope::{
		CurrentSchemaVersion::Const as CurrentSchemaVersion,
		SchemaVersionField::Const as SchemaVersionField,
	},
	Validation::IsReservedKey::Fn as IsReservedKey,
};
use crate::dev_log;
