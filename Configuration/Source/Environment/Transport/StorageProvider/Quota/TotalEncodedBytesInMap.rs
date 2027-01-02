//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::TotalEncodedBytesInMap: returns the encoded size of every non-reserved entry in a plain map

/// Returns the encoded size of every non-reserved entry in a plain map.
pub(crate) fn Fn(Map: &BBTreeMap<String, Value>) -> usize {
	Map.iter().filter(|(Key, _)| !IsReservedKey(Key.as_str())).fold(
		0usize,
		|Total, (Key, Value)| {
			Total.saturating_add(Key.len()).saturating_add(EncodedSize(Value))
		},
	)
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
	Validation::IsReservedKey::Fn as IsReservedKey,
};
use crate::dev_log;
