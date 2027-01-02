//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::CountingWriter: counts the bytes `serde_json` writes without allocating a string, for the per-value size check on storage writes

/// Counts the bytes `serde_json` writes without allocating a string, for the
/// per-value size check on storage writes.
pub(crate) struct DebouncerCountingWriter(pub(crate) usize);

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

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
