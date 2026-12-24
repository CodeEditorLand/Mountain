//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::QueueStorageWrite: leaf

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

use super::super::Debouncers::GetGlobalDebouncer::Fn as GetGlobalDebouncer;
use super::super::Debouncers::GetWorkSpaceDebouncer::Fn as GetWorkSpaceDebouncer;
/// Queues one debounced write for `IsGlobalScope`'s path when the scope has a
/// path configured.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Map:Arc<BBTreeMap<String, Value>>,
) {
	let PathOption = if IsGlobalScope {
		Some(env.ApplicationState.GlobalMementoPath.lock().clone())
	} else {
		env.ApplicationState.WorkSpaceMementoPath.lock().clone()
	};

	if let Some(StoragePath) = PathOption {
		let Debouncer = if IsGlobalScope {
			GetGlobalDebouncer()
		} else {
			GetWorkSpaceDebouncer()
		};

		Debouncer.Queue(StoragePath, Map, Debouncer.clone());
	}
}
