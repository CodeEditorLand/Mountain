//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::FlushPendingWrites: leaf

/// Writes the supplied global and workspace storage maps to disk immediately,
/// bypassing the 100 ms debounce window. Called by `storage:optimize` so
/// extensions and VS Code storage services can force a checkpoint before a
/// hot-reload or workspace close.
///
/// First flushes the debouncers' pending snapshots, then writes each supplied
/// non-empty map. A path that is `None` or a map that is empty is skipped.
pub async fn Fn(
	GlobalPath:Option<std::path::PathBuf>,

	WorkSpacePath:Option<std::path::PathBuf>,

	GlobalData:HashMap<String, Value>,

	WorkSpaceData:HashMap<String, Value>,
) {
	FlushAllPendingWrites().await;

	match GlobalPath {
		Some(Path) => {
			if !GlobalData.is_empty() {
				SaveStorageToDisk(Path, GlobalData).await;
			}
		},

		None => {},
	}

	match WorkSpacePath {
		Some(Path) => {
			if !WorkSpaceData.is_empty() {
				SaveStorageToDisk(Path, WorkSpaceData).await;
			}
		},

		None => {},
	}
}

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

use super::FlushAllPendingWrites::Fn as FlushAllPendingWrites;
use super::super::super::Events::SaveStorageToDisk::Fn as SaveStorageToDisk;
