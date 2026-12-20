//! # Mountain::Environment::StorageProvider: `Storage::Provider::Trait` over JSON memento files
//!
//! ## Contract
//!
//! - `GetStorageValue(<IsGlobal>, <Key>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: reads the in-memory memento map; an empty key
//!   returns `Ok(None)` and a key over 1024 bytes returns `InvalidArgument`.
//! - `UpdateStorageValue(<IsGlobal>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: validates the key (non-empty, at most 1024 bytes)
//!   and the encoded value (at most 10 MB), updates the map, queues a debounced
//!   write, and emits `sky://storage/changed` with `{ scope, key, deleted }`.
//! - `GetAllStorage(<IsGlobal>) -> Result<Value, Error_Common::Enum>` /
//!   `SetAllStorage(<IsGlobal>, <State>) -> Result<(), Error_Common::Enum>`:
//!   read or replace the whole map; `SetAllStorage` queues a debounced write
//!   and emits `sky://storage/changed` with `key: null, deleted: false`.
//! - `FlushPendingWrites(<GlobalPath>, <WorkspacePath>, <GlobalData>,
//!   <WorkspaceData>)`: writes each supplied non-empty map to disk immediately.
//! - `MUST` persist atomically: write `<path>.tmp`, then rename it over the
//!   target (mechanism: `SaveStorageToDisk`).
//! - `MUST` coalesce rapid writes per scope through a 100 ms debouncer whose
//!   timer snapshots the map when it fires (mechanism:
//!   `StorageWriteDebouncer`).
//! - Refuses invalid keys/values with `InvalidArgument` (mechanism: `Result`);
//!   persistence and emit failures are logged and never propagated.
//!
//! ## Limits
//!
//! - Persistence is best-effort: `SaveStorageToDisk` logs and returns on
//!   serialisation, directory, write or rename failure; no retry is attempted.
//! - `FlushPendingWrites` does not read or clear the debouncer's pending slot;
//!   it only writes the maps passed to it.
//! - Pending debounced writes are not flushed on shutdown by this module.
//! - `SetAllStorage` validates neither keys nor values and imposes no total
//!   size limit; a non-object `FullState` returns the serde error.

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

use bbtree::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Counts the bytes `serde_json` writes without allocating a string, for the
/// per-value size check on storage writes.
struct CountingWriter(usize);

impl std::io::Write for CountingWriter {
	fn write(&mut self, Buffer:&[u8]) -> std::io::Result<usize> {
		self.0 += Buffer.len();

		Ok(Buffer.len())
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Write-coalescing debouncer for storage scope.
/// Accumulates the latest map handle and path and schedules a single
/// disk write 100 ms after the first queued mutation in a burst. The
/// snapshot is taken when the timer fires, not on every key update.
struct StorageWriteDebouncer {
	/// Latest map handle and path queued for the next flush.
	Pending:Mutex<Option<(PathBuf, Arc<BBTreeMap<String, Value>>)>>,

	/// Whether a flush task is already scheduled.
	FlushScheduled:AtomicBool,
}

impl StorageWriteDebouncer {
	/// Creates a debouncer with no pending write and no scheduled flush.
	fn new() -> Arc<Self> {
		Arc::new(Self {
			FlushScheduled:AtomicBool::new(false),
			Pending:Mutex::new(None),
		})
	}

	/// Stores the latest `Path`/`Map` pair and schedules one flush 100 ms
	/// later if none is scheduled.
	fn Queue(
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

					let Item = Guard.take();

					// Clear the flag AFTER taking the data so a concurrent
					// Queue() call can't sneak in between store(false) and
					// take(), see the item as "already taken", and schedule
					// a second flush that writes nothing.
					Debouncer.FlushScheduled.store(false, Ordering::Release);

					Item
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

/// Process-wide debouncer for global-scope memento writes.
static GlobalDebouncer:OnceLock<Arc<StorageWriteDebouncer>> = OnceLock::new();

/// Process-wide debouncer for workspace-scope memento writes.
static WorkspaceDebouncer:OnceLock<Arc<StorageWriteDebouncer>> =
	OnceLock::new();

/// Returns the initialised global-scope debouncer.
fn GetGlobalDebouncer() -> Arc<StorageWriteDebouncer> {
	GlobalDebouncer.get_or_init(StorageWriteDebouncer::new).clone()
}

/// Returns the initialised workspace-scope debouncer.
fn GetWorkSpaceDebouncer() -> Arc<StorageWriteDebouncer> {
	WorkspaceDebouncer.get_or_init(StorageWriteDebouncer::new).clone()
}

/// Writes the supplied global and workspace storage maps to disk immediately,
/// bypassing the 100 ms debounce window. Called by `storage:optimize` so
/// extensions and VS Code storage services can force a checkpoint before a
/// hot-reload or workspace close.
///
/// Does not read or clear the debouncer's pending snapshot; a path that is
/// `None` or a map that is empty is skipped.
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
// compression for large datasets, migration/versioning, TTL / auto-expiry,
// binary data support, transaction (batch + rollback), sync via Air.

/// Emits `sky://storage/changed` so the shell and the workbench can observe
/// storage mutations. Emission failures are logged and never fail the write.
fn EmitStorageChanged(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Key:Option<&str>,

	Deleted:bool,
) {
	let Payload = json!({ "deleted": Deleted, "key": Key, "scope": (if IsGlobalScope { "global" } else { "workspace" }) });

	match env
		.ApplicationHandle
		.emit::<Value>(SkyEvent::Enum::StorageChanged.AsStr(), Payload)
	{
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to emit storage changed: {}",
				Error
			);
		},
	}
}

#[async_trait]
impl Storage::Provider::Trait for MountainEnvironment {
	/// Retrieves a value from either global or workspace storage.
	///
	/// Returns `Ok(None)` for an empty key.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the key exceeds 1024 bytes.
	async fn GetStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<Value>, Error_Common::Enum> {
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
			return Err(Error_Common::Enum::InvalidArgument {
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
	///
	/// A `None` value deletes the key. Validates the key length and the
	/// encoded value size, then queues a debounced write and emits
	/// `sky://storage/changed`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` for an empty or overlong key, or a value whose
	/// encoded JSON exceeds 10 MB.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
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
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key cannot be empty".into(),
			});
		}

		if Key.len() > 1024 {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		// If setting a value, validate it's not too large. A counting writer
		// measures the encoded size without allocating the JSON string the
		// value will be serialized into again on flush.
		match ValueToSet {
			Some(ref value) => {
				let mut Counter = CountingWriter(0);

				if serde_json::to_writer(&mut Counter, value).is_ok()
					&& Counter.0 > 10 * 1024 * 1024
				{
					// 10MB limit per value
					return Err(Error_Common::Enum::InvalidArgument {
						ArgumentName:"ValueToSet".into(),
						Reason:"Value size exceeds maximum allowed size of \
						        10MB"
							.into(),
					});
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

		let Deleted = ValueToSet.is_none();

		let ChangedKey = Key.clone();

		// Perform the in-memory update. The debouncer takes the map handle and
		// snapshots it when the timer fires: collecting the whole memento on
		// every key update was O(total storage) per write.
		match ValueToSet {
			Some(Value) => {
				let _ = StorageMap.insert(Key, Value);
			},

			None => {
				StorageMap.remove(&Key);
			},
		}

		match StoragePathOption {
			Some(StoragePath) => {
				// Coalesce rapid writes: queue the map and let the debouncer
				// emit a single disk write 100 ms after the burst ends.
				let Debouncer = if IsGlobalScope {
					GetGlobalDebouncer()
				} else {
					GetWorkSpaceDebouncer()
				};

				Debouncer.Queue(StoragePath, StorageMap, Debouncer.clone());
			},

			None => {},
		}

		EmitStorageChanged(
			self,
			IsGlobalScope,
			Some(ChangedKey.as_str()),
			Deleted,
		);

		Ok(())
	}

	/// Retrieves the entire storage map for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Error_Common::Enum> {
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

		// Build the JSON object directly from the map instead of collecting
		// a HashMap and converting it a second time.
		let mut Object = serde_json::Map::new();

		let _ = StorageMap.scan::<String, ()>(.., |Key, Value| {
			Object.insert(Key.clone(), Value.clone());

			std::ops::ControlFlow::Continue(())
		});

		Ok(Value::Object(Object))
	}

	/// Overwrites the entire storage map for a given scope and persists it.
	///
	/// # Errors
	///
	/// Returns a serde error when `FullState` is not a JSON object of values.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Error_Common::Enum> {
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

				Debouncer.Queue(StoragePath, StorageMap, Debouncer.clone());
			},

			None => {},
		}

		EmitStorageChanged(self, IsGlobalScope, None, false);

		Ok(())
	}
}

// --- Internal Helper Functions ---

/// Writes `Data` as pretty JSON to `Path` via a sibling `.tmp` file and a
/// rename; serialisation and filesystem failures are logged and return.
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
