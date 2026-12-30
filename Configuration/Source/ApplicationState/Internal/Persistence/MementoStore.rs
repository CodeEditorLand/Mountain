//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoStore: Mountain memento schema binding over Hosted::Persistence
//!
//! ## Contract
//!
//! - `Schema = "memento"` is the domain schema bound to the global
//!   `global.json` and workspace `storage.json` memento records. The on-disk
//!   envelope, legacy bare-map migration, corruption backups, atomic writes,
//!   shared per-path ordering, debounced coalescing and change notifications
//!   are owned by `Hosted::Persistence::Store`; this module only binds the
//!   Mountain schema and maps `Hosted::Persistence::Error` to
//!   `Error_Common::Enum`.
//! - `Load(<StorageFilePath>) -> BBTreeMap<String, Value>`: best-effort boot
//!   load; a missing, unreadable, corrupt or unsupported record yields an empty
//!   map after the owner has written its corruption backup.
//! - `Load_Result(<StorageFilePath>) -> Result<BBTreeMap<String, Value>,
//!   Error_Common::Enum>`: fallible load; a missing file yields an empty map.
//! - `Save(<StorageFilePath>, <MementoData>) -> Result<(),
//!   Error_Common::Enum>`: converts the map to a deterministically ordered
//!   entry map and atomically writes the current-version record through the
//!   shared store.
//! - `Queue(<StorageFilePath>, <MapHandle>)`: coalesces a deferred snapshot
//!   provider for the owner's debounced flush (used by the StorageProvider
//!   write path so both writers share one store, ordering gate and generation
//!   counter, and the snapshot is read from the live map at flush time).
//! - `Flush(<StorageFilePath>)` / `Flush_All()`: flush queued snapshots now;
//!   `Flush_All` drains every live owner store (including both memento scopes).
//!
//! ## Limits
//!
//! - This binding holds no serialization, temporary-file, backup or debounce
//!   logic of its own; all of it lives in `Hosted::Persistence`.
//! - Error descriptions are for logs, not a stable machine-readable contract.

/// Domain schema identifier for Mountain memento records.
pub const Schema:&str = "memento";

/// Best-effort memento load returning the entry map.
pub fn Load(StorageFilePath:&Path) -> BBTreeMap<String, Value> {
	let Store = match Store_Of(StorageFilePath) {
		Ok(Store) => Store,

		Err(Cause) => {
			dev_log!(
				"storage",
				"error: [MementoStore] Failed to open '{}': {}",
				StorageFilePath.display(),
				Cause
			);

			return BBTreeMap::new();
		},
	};

	match Store.Load() {
		Ok(Loaded) => Loaded.Record.Entries.into_iter().collect(),

		Err(Cause) => {
			dev_log!(
				"storage",
				"error: [MementoStore] Failed to load '{}': {}",
				StorageFilePath.display(),
				Cause
			);

			if let Some(Parent) = StorageFilePath.parent() {
				if !Parent.as_os_str().is_empty() && !Parent.exists() {
					if let Err(Why) = std::fs::create_dir_all(Parent) {
						dev_log!(
							"storage",
							"error: [MementoStore] Failed to create directory '{}': {Why}",
							Parent.display()
						);
					}
				}
			}

			BBTreeMap::new()
		},
	}
}

/// Fallible memento load returning the entry map.
pub fn Load_Result(
	StorageFilePath:&Path,
) -> Result<BBTreeMap<String, Value>, Error_Common::Enum> {
	let Store = Store_Of(StorageFilePath)?;

	let Loaded =
		Store.Load().map_err(|Cause| Map_Error(Cause, StorageFilePath))?;

	Ok(Loaded.Record.Entries.into_iter().collect())
}

/// Atomically saves `Data` through the shared `Hosted::Persistence` store.
pub fn Save(
	StorageFilePath:&Path,

	Data:&BBTreeMap<String, Value>,
) -> Result<(), Error_Common::Enum> {
	let Store = Store_Of(StorageFilePath)?;

	Store
		.Save(&{
			let Eliminated:bbtree::unsync::BBTreeMap<String, Value> = Data
				.iter()
				.map(|(Key, Value)| (Key.clone(), Value.clone()))
				.collect();

			Eliminated
		})
		.map(|_| ())
		.map_err(|Cause| {
			dev_log!(
				"storage",
				"error: [MementoStore] Failed to save memento to '{}': {}",
				StorageFilePath.display(),
				Cause
			);

			Map_Error(Cause, StorageFilePath)
		})
}

/// Queues the live scope map handle for the owner's coalesced debounced
/// flush. The snapshot is taken when the owner's timer fires or `Flush`
/// drains the pending snapshot, matching the previous debouncer's latest-map
/// semantics.
pub fn Queue(StorageFilePath:&Path, Map:Arc<BBTreeMap<String, Value>>) {
	match Store_Of(StorageFilePath) {
		Ok(Store) => {
			Store.Queue_Lazy(
				move || -> bbtree::unsync::BBTreeMap<String, Value> {
					Map.range_cloned::<String, _>(..).collect()
				},
			)
		},

		Err(Cause) => {
			dev_log!(
				"storage",
				"error: [MementoStore] Failed to open '{}' for queued write: {}",
				StorageFilePath.display(),
				Cause
			);
		},
	}
}

/// Flushes any queued snapshot for `StorageFilePath` now.
pub fn Flush(StorageFilePath:&Path) -> Result<(), Error_Common::Enum> {
	let Store = Store_Of(StorageFilePath)?;

	Store.Flush().map(|_| ()).map_err(|Cause| Map_Error(Cause, StorageFilePath))
}

/// Flushes every live `Hosted::Persistence` store now.
pub fn Flush_All() {
	if let Err(Cause) = HostedStore::Flush_All() {
		dev_log!(
			"storage",
			"error: [MementoStore] Failed to flush pending memento writes: {}",
			Cause
		);
	}
}

fn Store_Of(StorageFilePath:&Path) -> Result<HostedStore, Error_Common::Enum> {
	HostedStore::Open(StorageFilePath, HostedOptions::New(Schema))
		.map_err(|Cause| Map_Error(Cause, StorageFilePath))
}

fn Map_Error(Cause:HostedError, Path:&Path) -> Error_Common::Enum {
	let Description = Cause.to_string();

	match Cause {
		HostedError::FileSystemIO { .. } => {
			Error_Common::Enum::FileSystemIO {
				Description,

				Path:Path.to_path_buf(),
			}
		},

		_ => Error_Common::Enum::SerializationError { Description },
	}
}

use std::{path::Path, sync::Arc};

use bbtree::BBTreeMap;
use serde_json::Value;
use Common::Error::Common as Error_Common;
use Hosted::Persistence::{
	Error::Error as HostedError,
	Options::Options as HostedOptions,
	Store::Store as HostedStore,
};

use crate::dev_log;
