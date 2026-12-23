//! # LibraryMountain::Environment::StorageProvider: `Storage::Provider::Trait` over JSON memento files
//!
//! ## Contract
//!
//! - `GetStorageValue(<IsGlobal>, <Key>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: reads the in-memory memento map and opens an
//!   encrypted envelope when present; an empty key returns `Ok(None)` and a
//!   key over 1024 bytes returns `InvalidArgument`.
//! - `UpdateStorageValue(<IsGlobal>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: validates the key (non-empty, at most 1024 bytes)
//!   and the encoded value (at most 10 MB), updates the map, queues a debounced
//!   write, and emits `sky://storage/changed` with `{ scope, key, deleted,
//!   value }`; `value` is the unsealed value for an update and `null` for a
//!   delete.
//! - `GetAllStorage(<IsGlobal>) -> Result<Value, Error_Common::Enum>` /
//!   `SetAllStorage(<IsGlobal>, <State>) -> Result<(), Error_Common::Enum>`:
//!   read or replace the whole map (opening sealed values on read and sealing
//!   sensitive values on write); `SetAllStorage` queues a debounced write and
//!   emits `sky://storage/changed` with `key: null, deleted: false, value:
//!   null`.
//! - `FlushPendingWrites(<GlobalPath>, <WorkspacePath>, <GlobalData>,
//!   <WorkspaceData>)`: writes each supplied non-empty map to disk immediately.
//! - `MUST` enforce a 64 MB encoded-size quota per scope on
//!   `UpdateStorageValue` and `SetAllStorage`, refusing a write that would
//!   exceed it with `InvalidArgument`.
//! - `MUST` seal values for sensitive keys (keys containing `secret`,
//!   `password`, `passwd`, `token`, `credential`, `api_key`, `apikey`,
//!   `api-key`, `private_key`, `privatekey`, `access_key`, `accesskey` or
//!   `authorization`, case-insensitively) into a `{ "$land.encrypted":
//!   <base64> }` envelope using the machine-derived AES-256-GCM key, and
//!   open the envelope on read; non-sensitive values stay plain JSON.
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
//! - `SetAllStorage` validates neither individual keys nor individual values
//!   (only the total scope quota); a non-object `FullState` returns the serde
//!   error.
//! - Encryption is best-effort at rest: when the machine key cannot be
//!   derived the sensitive value is stored as plain JSON and a warning is
//!   logged. A sealed value that fails to open is omitted (read returns
//!   `Ok(None)`, `GetAllStorage` skips the key) rather than leaking ciphertext.
//! - Sealed values are bound to the machine-derived key; a changed machine id
//!   makes previously sealed values unreadable (omitted as above).
//! - Quota accounting scans the whole scope map and measures encoded JSON
//!   sizes (including sealed envelopes); key bytes are included, and the
//!   quota is per scope, not per extension.
//! - Direct readers of `MementoGlobalStorage` / `MementoWorkSpaceStorage`
//!   (outside this provider) see the sealed envelope for sensitive keys.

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

/// Maximum key length in bytes.
const MaximumKeyBytes:usize = 1024;

/// Maximum encoded value size in bytes (10 MB).
const MaximumValueBytes:usize = 10 * 1024 * 1024;

/// Maximum encoded size of one scope's whole memento map in bytes (64 MB).
const MaximumScopeBytes:usize = 64 * 1024 * 1024;

/// Field name of the sealed-value envelope stored for sensitive keys.
const EncryptedEnvelopeField:&str = "$land.encrypted";

/// Substrings that mark a storage key as sensitive. Matching is
/// case-insensitive and intentionally conservative; non-sensitive keys keep
/// plain JSON on disk.
const SensitiveKeyMarkers:&[&str] = &[
	"secret",
	"password",
	"passwd",
	"token",
	"credential",
	"api_key",
	"apikey",
	"api-key",
	"private_key",
	"privatekey",
	"access_key",
	"accesskey",
	"authorization",
];

/// Returns the encoded JSON size of `Value` in bytes, or 0 when it cannot be
/// serialised.
fn EncodedSize(Value:&Value) -> usize {
	let mut Counter = CountingWriter(0);

	match serde_json::to_writer(&mut Counter, Value) {
		Ok(()) => Counter.0,

		Err(_) => 0,
	}
}

#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	/// Sensitive-key markers are case-insensitive and conservative.
	#[test]
	fn sensitive_keys_are_detected_case_insensitively() {
		for Key in [
			"api_key",
			"API-KEY",
			"password",
			"userToken",
			"private_key",
			"authorization",
		] {
			assert!(IsSensitiveKey(Key), "{Key}");
		}

		for Key in ["theme", "editor.fontSize", "workspace.name"] {
			assert!(!IsSensitiveKey(Key), "{Key}");
		}
	}

	/// Encoded size counts the JSON bytes and the scope total includes keys.
	#[test]
	fn encoded_size_counts_json_bytes() {
		assert_eq!(EncodedSize(&json!("abc")), 5);

		assert_eq!(EncodedSize(&json!(1)), 1);

		let mut Map = BBTreeMap::new();

		let _ = Map.insert("k".to_string(), json!("v"));

		assert_eq!(TotalEncodedBytes(&Map), 1 + 3);

		assert_eq!(MaximumScopeBytes, 64 * 1024 * 1024);
	}

	/// A sensitive value seals into the envelope and opens back to the plain
	/// value; a non-sensitive value stays plain.
	#[tokio::test]
	async fn sensitive_value_round_trips_through_the_envelope() {
		let Plain = json!({ "token": "s3cret" });

		let Sealed = SealStorageValue("api_key", Plain.clone()).await;

		assert!(
			Sealed.get(EncryptedEnvelopeField).is_some(),
			"a sensitive value must seal: {Sealed}"
		);

		assert_eq!(
			OpenStorageValue("api_key", &Sealed).await,
			Some(Plain),
			"the sealed value must open back to the plain value"
		);

		let Open = json!("plain");

		assert_eq!(SealStorageValue("theme", Open.clone()).await, Open);

		assert_eq!(OpenStorageValue("theme", &Open).await, Some(Open));
	}

	/// A tampered envelope is omitted rather than returned as ciphertext.
	#[tokio::test]
	async fn unopenable_envelope_is_omitted() {
		let Tampered = json!({ "$land.encrypted": "not-a-valid-ciphertext" });

		assert_eq!(OpenStorageValue("api_key", &Tampered).await, None);
	}
}

/// Returns whether `Key` names a sensitive value that must be sealed at rest.
fn IsSensitiveKey(Key:&str) -> bool {
	let Lower = Key.to_ascii_lowercase();

	SensitiveKeyMarkers
		.iter()
		.any(|Marker| Lower.contains(Marker))
}

/// Returns the encoded size of one whole scope map, including key bytes.
fn TotalEncodedBytes(Map:&BBTreeMap<String, Value>) -> usize {
	let mut Total = 0usize;

	let _ = Map.scan::<String, ()>(.., |Key, Value| {
		Total = Total
			.saturating_add(Key.len())
			.saturating_add(EncodedSize(Value));

		std::ops::ControlFlow::Continue(())
	});

	Total
}

/// Seals a borrowed value for a sensitive key into a
/// `{ "$land.encrypted": <base64> }` envelope. Non-sensitive keys and sealing
/// failures keep the plain value.
async fn SealStorageValueRef(Key:&str, Value:&Value) -> Value {
	if !IsSensitiveKey(Key) {
		return Value.clone();
	}

	let Plaintext = match serde_json::to_string(Value) {
		Ok(Text) => Text,

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to serialise sensitive value \
				 for key '{}'; storing plain: {}",
				Key,
				Error
			);

			return Value.clone();
		},
	};

	match crate::IPC::WindServiceHandlers::Encryption::Encrypt::Fn(vec![
		json!(Plaintext),
	])
	.await
	{
		Ok(Sealed) => {
			match Sealed.as_str() {
				Some(Ciphertext) if !Ciphertext.is_empty() => {
					let mut Envelope = serde_json::Map::new();

					Envelope.insert(
						EncryptedEnvelopeField.to_string(),
						Value::String(Ciphertext.to_string()),
					);

					Value::Object(Envelope)
				},

				_ => Value.clone(),
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] encryption unavailable for key '{}'; \
				 storing plain: {}",
				Key,
				Error
			);

			Value.clone()
		},
	}
}

/// Seals an owned value for a sensitive key; wrapper around
/// `SealStorageValueRef` for callers that already own the value.
async fn SealStorageValue(Key:&str, Value:Value) -> Value {
	SealStorageValueRef(Key, &Value).await
}

/// Opens a sealed value envelope for a sensitive key, returning the plain JSON
/// value. A non-sensitive key or a value that is not an envelope is returned
/// unchanged; an envelope that cannot be opened returns `None` so ciphertext
/// is never handed to a caller.
async fn OpenStorageValue(Key:&str, Stored:&Value) -> Option<Value> {
	if !IsSensitiveKey(Key) {
		return Some(Stored.clone());
	}

	let Ciphertext = match Stored.get(EncryptedEnvelopeField) {
		Some(Value::String(Ciphertext)) => Ciphertext.clone(),

		_ => return Some(Stored.clone()),
	};

	match crate::IPC::WindServiceHandlers::Encryption::Decrypt::Fn(vec![
		json!(Ciphertext),
	])
	.await
	{
		Ok(Plain) => {
			match Plain.as_str() {
				Some(Text) if !Text.is_empty() => {
					match serde_json::from_str(Text) {
						Ok(Value) => Some(Value),

						Err(Error) => {
							dev_log!(
								"storage",
								"warn: [StorageProvider] sealed value did not \
								 decode as JSON; omitting: {}",
								Error
							);

							None
						},
					}
				},

				_ => {
					dev_log!(
						"storage",
						"warn: [StorageProvider] sealed value could not be \
						 opened; omitting"
					);

					None
				},
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] decryption unavailable; omitting \
				 sealed value: {}",
				Error
			);

			None
		},
	}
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

// TODO: per-extension quotas, compression for large datasets,
// migration/versioning, TTL / auto-expiry, binary data support, transaction
// (batch + rollback), sync via Air.

/// Emits `sky://storage/changed` so the shell and the workbench can observe
/// storage mutations. The payload always carries `scope`, `key`, `deleted`
/// and `value`; `value` is the unsealed value for a non-delete key update and
/// `null` for a delete or a whole-map replacement. Emission failures are
/// logged and never fail the write.
fn EmitStorageChanged(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Key:Option<&str>,

	Deleted:bool,

	ChangedValue:Option<&Value>,
) {
	let Payload = json!({
		"deleted": Deleted,
		"key": Key,
		"scope": (if IsGlobalScope { "global" } else { "workspace" }),
		"value": (match Deleted {
			true => Value::Null,

			false => ChangedValue.cloned().unwrap_or(Value::Null),
		}),
	});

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
		dev_log!(
			"storage",
			"[StorageProvider] Getting value from {} scope for key: {}",
			(if IsGlobalScope { "Global" } else { "Workspace" }),
			Key
		);

		// Validate key to prevent injection or invalid storage paths
		if Key.is_empty() {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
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

		let Stored = StorageMap.read(Key, |_, Value| Value.clone());

		match Stored {
			Some(Stored) => Ok(OpenStorageValue(Key, &Stored).await),

			None => Ok(None),
		}
	}

	/// Updates or deletes a value in either global or workspace storage.
	///
	/// A `None` value deletes the key. Validates the key length and the
	/// encoded value size, enforces the per-scope quota, seals a sensitive
	/// value, then queues a debounced write and emits `sky://storage/changed`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` for an empty or overlong key, a value whose
	/// encoded JSON exceeds 10 MB, or a write that would exceed the 64 MB
	/// per-scope quota.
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

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		// If setting a value, validate it's not too large. `EncodedSize`
		// measures the encoded size without allocating the JSON string the
		// value will be serialized into again on flush.
		match ValueToSet {
			Some(ref value) => {
				if EncodedSize(value) > MaximumValueBytes {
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

		// Seal sensitive values before they enter the map so the in-memory
		// map and the persisted file hold the same at-rest form. `ValueToSet`
		// stays available so the change event can carry the unsealed value.
		let StoredValue = match ValueToSet.as_ref() {
			Some(Value) => Some(SealStorageValueRef(&Key, Value).await),

			None => None,
		};

		// Enforce the per-scope quota against the projected post-write map.
		// Deletions are always allowed.
		if let Some(ref Stored) = StoredValue {
			let ExistingBytes = StorageMap
				.read(Key.as_str(), |StoredKey, StoredValue| {
					StoredKey
						.len()
						.saturating_add(EncodedSize(StoredValue))
				})
				.unwrap_or(0);

			let Projected = TotalEncodedBytes(StorageMap.as_ref())
				.saturating_sub(ExistingBytes)
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Stored));

			if Projected > MaximumScopeBytes {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"ValueToSet".into(),
					Reason:format!(
						"Storage quota exceeded: {} bytes would exceed the \
						 {} byte scope limit",
						Projected, MaximumScopeBytes
					),
				});
			}
		}

		// Perform the in-memory update. The debouncer takes the map handle and
		// snapshots it when the timer fires: collecting the whole memento on
		// every key update was O(total storage) per write.
		match StoredValue {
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
			if Deleted { None } else { ValueToSet.as_ref() },
		);

		Ok(())
	}

	/// Retrieves the entire storage map for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Getting all values from {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		// Snapshot the entries first, then open any sealed envelopes. The
		// scan closure is synchronous, so decryption cannot run inside it.
		let mut Entries:Vec<(String, Value)> = Vec::new();

		let _ = StorageMap.scan::<String, ()>(.., |Key, Value| {
			Entries.push((Key.clone(), Value.clone()));

			std::ops::ControlFlow::Continue(())
		});

		let mut Object = serde_json::Map::new();

		for (Key, Stored) in Entries {
			if let Some(Value) = OpenStorageValue(&Key, &Stored).await {
				Object.insert(Key, Value);
			}
		}

		Ok(Value::Object(Object))
	}

	/// Overwrites the entire storage map for a given scope and persists it.
	///
	/// # Errors
	///
	/// Returns a serde error when `FullState` is not a JSON object of values,
	/// and `InvalidArgument` when the sealed state would exceed the 64 MB
	/// per-scope quota.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Setting all values for {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		let mut DeserializedState:HashMap<String, Value> =
			serde_json::from_value(FullState)?;

		// Seal sensitive entries before they enter the map. Validate the
		// total quota before mutating anything so a refused bulk write leaves
		// the existing state untouched.
		let ExistingKeys:Vec<String> =
			DeserializedState.keys().cloned().collect();

		for ExistingKey in ExistingKeys {
			if let Some(Value) = DeserializedState.remove(&ExistingKey) {
				let Sealed = SealStorageValue(&ExistingKey, Value).await;

				DeserializedState.insert(ExistingKey, Sealed);
			}
		}

		let TotalBytes = DeserializedState.iter().fold(0usize, |Total, (Key, Value)| {
			Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value))
		});

		if TotalBytes > MaximumScopeBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"FullState".into(),
				Reason:format!(
					"Storage quota exceeded: {} bytes exceeds the {} byte \
					 scope limit",
					TotalBytes, MaximumScopeBytes
				),
			});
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

		EmitStorageChanged(self, IsGlobalScope, None, false, None);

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
