//! # StorageProvider (Environment)
//!
//! Implements the `Storage::Provider::Trait` trait for `MountainEnvironment`.
//! Contains the core logic for Memento storage: reading from and writing to
//! JSON storage files on disk.
//!
//! ## Storage scopes
//!
//! - **Global** (`IsGlobalScope = true`) - application-level key-value store
//!   shared across all workspaces; persisted to `GlobalMementoPath`. Used for
//!   user preferences, extension state.
//! - **Workspace** (`IsGlobalScope = false`) - workspace-specific state;
//!   persisted to `WorkSpaceMementoPath` (reloaded on workspace change via
//!   `UpdateWorkSpaceMementoPathAndReload`). Used for workspace configs.
//!
//! ## Storage operations
//!
//! - `GetStorageValue(scope, key)` - reads from in-memory `HashMap`; returns
//!   `None` for missing or empty keys; rejects keys > 1 024 chars.
//! - `UpdateStorageValue(scope, key, value)` - inserts or removes key; rejects
//!   values > 10 MB; spawns async `SaveStorageToDisk` after each mutation.
//! - `GetAllStorage(scope)` - returns the full in-memory map as JSON.
//! - `SetAllStorage(scope, state)` - overwrites the full map and persists.
//!
//! ## Async persistence
//!
//! All disk writes go through `SaveStorageToDisk`, which is spawned via
//! `tokio::spawn` so the trait call returns immediately. The function creates
//! parent directories as needed and logs errors without propagating them
//! (fire-and-forget pattern). Writes are atomic: the JSON is written to a
//! sibling `<path>.tmp` file and renamed over the target, so a crash
//! mid-write leaves the previous file intact.
//!
//! ## VS Code reference
//!
//! - `vs/platform/storage/common/storageService.ts`
//! - `vs/platform/storage/common/memento.ts`

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicBool, Ordering},
	},
};

use CommonLibrary::{Error::Common, Storage, Storage::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use tokio::fs;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Write-coalescing debouncer for storage scope.
/// Accumulates the latest data snapshot and schedules a single
/// disk write 100 ms after the first queued mutation in a burst.
struct StorageWriteDebouncer {
	Pending:Mutex<Option<(PathBuf, HashMap<String, Value>)>>,

	FlushScheduled:AtomicBool,
}

impl StorageWriteDebouncer {
	fn new() -> Arc<Self> {
		Arc::new(Self {
			Pending:Mutex::new(None),
			FlushScheduled:AtomicBool::new(false),
		})
	}

	fn Queue(
		&self,

		Path:PathBuf,

		Data:HashMap<String, Value>,

		Debouncer:Arc<Self>,
	) {
		match self.Pending.lock() {
			Ok(mut Guard) => {
				*Guard = Some((Path, Data));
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

					let Item = Guard.take();

					// Clear the flag AFTER taking the data so a concurrent
					// Queue() call can't sneak in between store(false) and
					// take(), see the item as "already taken", and schedule
					// a second flush that writes nothing.
					Debouncer.FlushScheduled.store(false, Ordering::Release);

					Item
				};

				match Item {
					Some((StoragePath, StorageData)) => {
						SaveStorageToDisk(StoragePath, StorageData).await;
					},

					_ => {},
				}
			});
		}
	}
}

static GLOBAL_DEBOUNCER:OnceLock<Arc<StorageWriteDebouncer>> = OnceLock::new();

static WORKSPACE_DEBOUNCER:OnceLock<Arc<StorageWriteDebouncer>> =
	OnceLock::new();

fn GetGlobalDebouncer() -> Arc<StorageWriteDebouncer> {
	GLOBAL_DEBOUNCER.get_or_init(StorageWriteDebouncer::new).clone()
}

fn GetWorkSpaceDebouncer() -> Arc<StorageWriteDebouncer> {
	WORKSPACE_DEBOUNCER.get_or_init(StorageWriteDebouncer::new).clone()
}

/// Immediately flush any pending write for both global and workspace storage
/// to disk, bypassing the 100 ms debounce window. Called by `storage:optimize`
/// so extensions and VS Code storage services can force a checkpoint before a
/// hot-reload or workspace close.
pub async fn FlushPendingWrites(
	GlobalPath:Option<std::path::PathBuf>,

	WorkSpacePath:Option<std::path::PathBuf>,

	GlobalData:HashMap<String, Value>,

	WorkSpaceData:HashMap<String, Value>,
) {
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

// TODO: storage quotas per extension, encryption for sensitive values,
// compression for large datasets, migration/versioning, storage change
// notifications/watchers, TTL / auto-expiry, binary data support,
// transaction (batch + rollback), sync via Air.
#[async_trait]
impl Storage::Provider::Trait for MountainEnvironment {
	/// Retrieves a value from either global or workspace storage.
	/// Includes defensive validation to prevent invalid keys and invalid JSON.
	async fn GetStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<Value>, Common::Enum> {
		let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

		dev_log!(
			"storage",
			"[StorageProvider] Getting value from {} scope for key: {}",
			ScopeName,
			Key
		);

		// Validate key to prevent injection or invalid storage paths
		if Key.is_empty() {
			return Ok(None);
		}

		if Key.len() > 1024 {
			return Err(Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		Ok(StorageMap.read(Key, |_, Value| Value.clone()))
	}

	/// Updates or deletes a value in either global or workspace storage.
	/// Includes comprehensive validation for key length, value size, and JSON
	/// validity.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,
	) -> Result<(), Common::Enum> {
		let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

		// Per-key updates fire at every workbench state change (sidebar
		// view state, panel layout, editor tab order, telemetry opt-ins).
		// Short-form + long-form both emit under `storage-verbose` so the
		// default log stays clean; `Trace=storage-verbose` restores
		// the original verbose tracing.
		if crate::IPC::DevLog::IsShort::Fn() {
			dev_log!("storage-verbose", "update {} {}", ScopeName, Key);
		} else {
			dev_log!(
				"storage-verbose",
				"[StorageProvider] Updating value in {} scope for key: {}",
				ScopeName,
				Key
			);
		}

		// Validate key to prevent injection or invalid storage paths
		if Key.is_empty() {
			return Err(Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key cannot be empty".into(),
			});
		}

		if Key.len() > 1024 {
			return Err(Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		// If setting a value, validate it's not too large
		match ValueToSet {
			Some(ref value) => {
				match serde_json::to_string(value) {
					Ok(json_string) => {
						if json_string.len() > 10 * 1024 * 1024 {
							// 10MB limit per value
							return Err(Common::Enum::InvalidArgument {
								ArgumentName:"ValueToSet".into(),
								Reason:"Value size exceeds maximum allowed \
								        size of 10MB"
									.into(),
							});
						}
					},

					Err(_) => {},
				}
			},

			None => {},
		}

		let (StorageMap, StoragePathOption) = if IsGlobalScope {
			(
				self.ApplicationState
					.Configuration
					.MementoGlobalStorage
					.clone(),
				Some(self.ApplicationState.GlobalMementoPath.lock().clone()),
			)
		} else {
			(
				self.ApplicationState
					.Configuration
					.MementoWorkSpaceStorage
					.clone(),
				self.ApplicationState.WorkSpaceMementoPath.lock().clone(),
			)
		};

		// Perform the in-memory update.
		let DataToSave = {
			match ValueToSet {
				Some(Value) => {
					let _ = StorageMap.insert(Key, Value);
				},

				None => {
					StorageMap.remove(&Key);
				},
			}

			StorageMap
				.range_cloned::<String, _>(..)
				.collect::<HashMap<String, Value>>()
		};

		match StoragePathOption {
			Some(StoragePath) => {
				// Coalesce rapid writes: queue the latest snapshot and let the
				// debouncer emit a single disk write 100 ms after the burst
				// ends.
				let Debouncer = if IsGlobalScope {
					GetGlobalDebouncer()
				} else {
					GetWorkSpaceDebouncer()
				};

				Debouncer.Queue(StoragePath, DataToSave, Debouncer.clone());
			},

			None => {},
		}

		Ok(())
	}

	/// Retrieves the entire storage map for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Common::Enum> {
		let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

		dev_log!(
			"storage-verbose",
			"[StorageProvider] Getting all values from {} scope.",
			ScopeName
		);

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		Ok(serde_json::to_value(
			StorageMap
				.range_cloned::<String, _>(..)
				.collect::<HashMap<String, Value>>(),
		)?)
	}

	/// Overwrites the entire storage map for a given scope and persists it.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Common::Enum> {
		let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

		dev_log!(
			"storage-verbose",
			"[StorageProvider] Setting all values for {} scope.",
			ScopeName
		);

		let DeserializedState:HashMap<String, Value> =
			serde_json::from_value(FullState)?;

		let (StorageMap, StoragePathOption) = if IsGlobalScope {
			(
				self.ApplicationState
					.Configuration
					.MementoGlobalStorage
					.clone(),
				Some(self.ApplicationState.GlobalMementoPath.lock().clone()),
			)
		} else {
			(
				self.ApplicationState
					.Configuration
					.MementoWorkSpaceStorage
					.clone(),
				self.ApplicationState.WorkSpaceMementoPath.lock().clone(),
			)
		};

		// Update in-memory state
		let mut Keys = Vec::new();

		let _ = StorageMap.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			StorageMap.remove(&Key);
		}

		for (Key, Value) in &DeserializedState {
			let _ = StorageMap.insert(Key.clone(), Value.clone());
		}

		// Persist to disk via the scope-correct debouncer so a workspace
		// bulk-save and a global bulk-save never share the same Pending slot.
		match StoragePathOption {
			Some(StoragePath) => {
				let Debouncer = if IsGlobalScope {
					GetGlobalDebouncer()
				} else {
					GetWorkSpaceDebouncer()
				};

				Debouncer.Queue(
					StoragePath,
					DeserializedState,
					Debouncer.clone(),
				);
			},

			None => {},
		}

		Ok(())
	}
}

// --- Internal Helper Functions ---

/// An internal helper function to asynchronously write the storage map to a
/// file.
async fn SaveStorageToDisk(Path:PathBuf, Data:HashMap<String, Value>) {
	// Fires on every `storage:updateItems` that mutates the global map
	// (~50 per session during workbench boot alone). The failure path
	// below logs unconditionally; the success path is per-call noise.
	dev_log!(
		"storage-verbose",
		"[StorageProvider] Persisting storage to disk: {}",
		Path.display()
	);

	match serde_json::to_string_pretty(&Data) {
		Ok(JSONString) => {
			match Path.parent() {
				Some(ParentDirectory) => {
					match fs::create_dir_all(ParentDirectory).await {
						Err(Error) => {
							dev_log!(
								"storage",
								"error: [StorageProvider] Failed to create \
								 parent directory for '{}': {}",
								Path.display(),
								Error
							);

							return;
						},

						Ok(_) => {},
					}
				},

				None => {},
			}

			// Atomic write: persist to a sibling temp file, then rename over
			// the target. `rename` is atomic on POSIX, so a crash mid-write
			// leaves the previous storage file intact instead of truncated
			// JSON.
			let TempPath = {
				let mut TempOSString = Path.as_os_str().to_os_string();

				TempOSString.push(".tmp");

				PathBuf::from(TempOSString)
			};

			match fs::write(&TempPath, JSONString).await {
				Err(Error) => {
					dev_log!(
						"storage",
						"error: [StorageProvider] Failed to write temp \
						 storage file '{}': {}",
						TempPath.display(),
						Error
					);

					return;
				},

				Ok(_) => {},
			}

			match fs::rename(&TempPath, &Path).await {
				Err(Error) => {
					dev_log!(
						"storage",
						"error: [StorageProvider] Failed to rename temp \
						 storage file '{}' over '{}': {}",
						TempPath.display(),
						Path.display(),
						Error
					);

					let _ = fs::remove_file(&TempPath).await;
				},

				Ok(_) => {},
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"error: [StorageProvider] Failed to serialize storage data \
				 for '{}': {}",
				Path.display(),
				Error
			);
		},
	}
}
