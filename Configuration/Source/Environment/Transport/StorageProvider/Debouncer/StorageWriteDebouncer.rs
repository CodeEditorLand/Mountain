//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::StorageWriteDebouncer: leaf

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
/// Write-coalescing debouncer for storage scope.
/// Accumulates the latest map handle and path and schedules a single
/// disk write 100 ms after the first queued mutation in a burst. The
/// snapshot is taken when the timer fires, not on every key update.
pub(in crate::Environment::Transport::StorageProvider) struct Struct {
	/// Latest map handle and path queued for the next flush.
	pub(in crate::Environment::Transport::StorageProvider) Pending:Mutex<Option<(PathBuf, Arc<BBTreeMap<String, Value>>)>>,

	/// Whether a flush task is already scheduled.
	pub(in crate::Environment::Transport::StorageProvider) FlushScheduled:AtomicBool,
}

pub mod new;

pub mod Queue;

pub mod FlushNow;
