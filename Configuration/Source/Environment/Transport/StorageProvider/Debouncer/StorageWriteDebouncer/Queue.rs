//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::StorageWriteDebouncer::Queue: leaf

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
/// Stores the latest `Path`/`Map` pair and schedules one flush 100 ms
	/// later if none is scheduled.
	pub(in crate::Environment::Transport::StorageProvider) fn Queue(
		&self,

		Path:PathBuf,

		Map:Arc<BBTreeMap<String, Value>>,

		Debouncer:Arc<Self>,
	) {
		match self.Pending.lock() {
			Ok(mut Guard) => {
				*Guard = Some((Path, Map));
			},

			Err(_) => {},
		}

		if !self.FlushScheduled.swap(true, Ordering::AcqRel) {
			tokio::spawn(async move {
				tokio::time::sleep(std::time::Duration::from_millis(100)).await;

				let Item = {
					let mut Guard = Debouncer
						.Pending
						.lock()
						.unwrap_or_else(|e| e.into_inner());

					// Clear the flag AFTER taking the data so a concurrent
					// Queue() call can't sneak in between store(false) and
					// take(), see the item as "already taken", and schedule
					// a second flush that writes nothing.
					Debouncer.FlushScheduled.store(false, Ordering::Release);

					Guard.take()
				};

				match Item {
					Some((StoragePath, StorageMap)) => {
						SaveStorageToDisk(StoragePath, {
							let Eliminated:HashMap<String, Value> = StorageMap
								.range_cloned::<String, _>(..)
								.collect();

							Eliminated
						})
						.await;
					},

					_ => {},
				}
			});
		}
	}
}
