//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::OwnerOfKey: returns the extension owner of `Key`: the segment before the first `:` or `/`, or `default` when the key has no separator or starts with one

/// Returns the extension owner of `Key`: the segment before the first `:` or
/// `/`, or `default` when the key has no separator or starts with one.
pub(crate) fn Fn(Key: &str) -> &str {
	match Key.find(|Character: char| Character == ':' || Character == '/') {
		Some(Index) if Index > 0 => &Key[..Index],

		_ => "default",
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
