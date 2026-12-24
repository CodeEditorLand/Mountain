//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::GetWorkSpaceDebouncer: leaf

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
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

use super::super::StorageWriteDebouncer::Struct as StorageWriteDebouncer;
use super::WorkspaceDebouncer::Const as WorkspaceDebouncer;
/// Returns the initialised workspace-scope debouncer.
pub(in crate::Environment::Transport::StorageProvider) fn Fn() -> Arc<StorageWriteDebouncer> {
	WorkspaceDebouncer.get_or_init(StorageWriteDebouncer::new).clone()
}
