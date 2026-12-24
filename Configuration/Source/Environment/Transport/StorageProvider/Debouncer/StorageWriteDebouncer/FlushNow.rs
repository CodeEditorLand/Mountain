//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::StorageWriteDebouncer::FlushNow: leaf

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

use super::super::super::Events::SaveStorageToDisk::Fn as SaveStorageToDisk;
use super::Struct as StorageWriteDebouncer;

impl StorageWriteDebouncer {
/// Flushes the currently pending snapshot immediately, if any. The timer
	/// task, if it is still running, finds an empty slot and writes nothing.
	pub(in crate::Environment::Transport::StorageProvider) async fn FlushNow(&self) {
		let Item = {
			let mut Guard =
				self.Pending.lock().unwrap_or_else(|Error| Error.into_inner());

			self.FlushScheduled.store(false, Ordering::Release);

			Guard.take()
		};

		if let Some((StoragePath, StorageMap)) = Item {
			let Data:HashMap<String, Value> =
				StorageMap.range_cloned::<String, _>(..).collect();

			SaveStorageToDisk(StoragePath, Data).await;
		}
	}
}
