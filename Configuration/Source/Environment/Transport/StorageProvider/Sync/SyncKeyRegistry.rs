//! # LibraryMountain::Environment::Transport::StorageProvider::Sync::SyncKeyRegistry: process-wide registry of extension-declared sync keys, keyed by `scope\u{1f}extensionId`

/// Process-wide registry of extension-declared sync keys, keyed by
/// `scope\u{1f}extensionId`. One generation-fenced session scope:
/// `ClearSyncKeys` empties it and advances its generation when an extension
/// host exits, is killed or a fresh one is launched.
pub(crate) static Const: Hosted::SessionScope::SessionScope<String, Vec<String>> =
	Hosted::SessionScope::SessionScope::New();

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
