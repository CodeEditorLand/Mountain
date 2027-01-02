//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::OwnerEncodedBytesInMap: returns the encoded size of one owner's entries in a plain map, excluding reserved metadata

/// Returns the encoded size of one owner's entries in a plain map, excluding
/// reserved metadata.
pub(crate) fn Fn(Map: &BBTreeMap<String, Value>, Owner: &str) -> usize {
	Map.iter()
		.filter(|(Key, _)| {
			!IsReservedKey(Key.as_str()) && OwnerOfKey(Key.as_str()) == Owner
		})
		.fold(0usize, |Total, (Key, Value)| {
			Total.saturating_add(Key.len()).saturating_add(EncodedSize(Value))
		})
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
	Compression::EncodedSize::Fn as EncodedSize,
	Validation::{
		IsReservedKey::Fn as IsReservedKey,
		OwnerOfKey::Fn as OwnerOfKey,
	},
};
use crate::dev_log;
