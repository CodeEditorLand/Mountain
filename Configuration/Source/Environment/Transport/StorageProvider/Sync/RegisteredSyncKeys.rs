//! # LibraryMountain::Environment::Transport::StorageProvider::Sync::RegisteredSyncKeys: leaf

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

use super::SyncKeys::Fn as SyncKeys;
/// Returns the deduplicated registered sync keys for one scope.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(IsGlobalScope:bool) -> Vec<String> {
	let Prefix =
		format!("{}\u{1f}", if IsGlobalScope { "global" } else { "workspace" });

	let Guard = match SyncKeys().lock() {
		Ok(Guard) => Guard,

		Err(Error) => Error.into_inner(),
	};

	let mut Seen = HashSet::new();

	let mut Keys = Vec::new();

	for (RegistryKey, EntryKeys) in Guard.iter() {
		if !RegistryKey.starts_with(&Prefix) {
			continue;
		}

		for Key in EntryKeys {
			if Seen.insert(Key.clone()) {
				Keys.push(Key.clone());
			}
		}
	}

	Keys
}
