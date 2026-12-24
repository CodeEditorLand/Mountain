//! # LibraryMountain::Environment::Transport::StorageProvider::Sync::SyncKeys: leaf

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

use super::SyncKeyRegistry::Const as SyncKeyRegistry;
/// Returns the sync-key registry, initialising it on first use.
pub(in crate::Environment::Transport::StorageProvider) fn Fn() -> &'static Mutex<HashMap<String, Vec<String>>> {
	SyncKeyRegistry.get_or_init(|| Mutex::new(HashMap::new()))
}
