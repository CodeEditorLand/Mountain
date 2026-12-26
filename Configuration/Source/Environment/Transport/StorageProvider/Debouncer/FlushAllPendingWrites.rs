//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::FlushAllPendingWrites: leaf

/// Flushes the pending debounced snapshot for both scopes immediately. Called
/// from the shutdown save path before the final memento write so a workspace
/// debounce window cannot be lost on exit.
pub async fn Fn() {

	GetGlobalDebouncer().FlushNow().await;

	GetWorkSpaceDebouncer().FlushNow().await;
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

use super::{
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	GetGlobalDebouncer::Fn as GetGlobalDebouncer,
	GetWorkSpaceDebouncer::Fn as GetWorkSpaceDebouncer,
};

use crate::dev_log;
