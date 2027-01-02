//! # LibraryMountain::Environment::Workspace::SynchronizationProvider: local user-data snapshot sync
//!
//! ## Contract
//!
//! - `PushUserData(<UserData>) -> Result<(), Error_Common::Enum>`: requires a
//!   JSON object whose serialised `{ data, updatedAt }` snapshot is at most
//!   `MaxSnapshotBytes`, and writes `data` and `updatedAt` (unix seconds) as
//!   the typed `sync-userdata` record at `<FiddeeRoot>/sync/userdata.json`
//!   through the shared `Hosted::Persistence::Store` owner (versioned envelope,
//!   schema validation, atomic `Hosted::File::Writes::WriteAtomic` write).
//! - `PullUserData() -> Result<Value, Error_Common::Enum>`: loads the typed
//!   record through the shared `Hosted::Persistence::Store` owner; the schema
//!   validates that `data` is an object and `updatedAt` is a finite
//!   non-negative number, and returns `data`. Returns `Ok(Value::Null)` when
//!   the file does not exist. A legacy `{ data, updatedAt }` envelope is a bare
//!   object map and migrates on read.
//! - `MUST` write the snapshot atomically through the persistence owner
//!   (mechanism: `Hosted::Persistence::Store::Save` ->
//!   `Hosted::File::Writes::WriteAtomic`).
//! - Refuses a non-object payload, an unreadable sync file, invalid JSON, an
//!   envelope that is not an object, a non-object `data` field or a
//!   missing/non-numeric `updatedAt` with `Error_Common::Enum::IPCError` naming
//!   the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Local machine only; no remote sync.
//! - Not the Settings Sync store backend: the Land sync store and the
//!   shared-process channel surface live in
//!   `IPC::WindServiceHandlers::UserData::UserDataSync` (store record at
//!   `<FiddeeRoot>/sync/store`, store URL `fiddee://sync-store`), and Sky's
//!   `WorkbenchCapabilityOf(Variant)` reports `SettingsSync: Stock`. This owner
//!   stays the local push/pull snapshot exposed as the `ProjectSynchronization`
//!   provider.
//! - `PushUserData` validates only that the payload is an object and that the
//!   serialised snapshot fits `MaxSnapshotBytes`; it does not validate the
//!   meaning of individual user-data keys.
//! - `PullUserData` validates `updatedAt` is a non-negative finite number and
//!   logs it, but does not compare it with any local timestamp, reject stale
//!   snapshots or resolve conflicts; the returned value is still only `data`.
//! - A malformed payload is backed up by the persistence owner as
//!   `<path>.json.corrupted.<millis>` before the read error is returned.
//! - `PushUserData` is asynchronous at its trait boundary but performs the
//!   atomic write synchronously inside the persistence owner.
//!
//! Because: Settings Sync needs a durable local snapshot so a push is not
//! discarded and a later pull returns what was pushed.

#[async_trait]
impl Synchronization::ProjectSynchronization for MountainEnvironment {
	/// Writes the user-data snapshot to the local sync file.
	///
	/// # Errors
	///
	/// Returns `IPCError` when `UserData` is not an object, or when the
	/// persistence owner refuses the schema, validation or atomic write.
	async fn PushUserData(
		&self,

		UserData: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !UserData.is_object() {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description: String::from(
					"PushUserData expects a JSON object payload",
				),
			});
		}

		let Target = SnapshotPath::Fn();

		let Persistence_Store = Hosted::Persistence::Store::Store::Open(
			&Target,
			Hosted::Persistence::Options::Options::New(SnapshotPath::Schema),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"sync snapshot {} unavailable: {Error}",
					Target.display()
				),
			}
		})?;

		let UpdatedAt = Hosted::Time::Now_Seconds::Fn();

		let mut Entries = BBTreeMap::new();

		Entries.insert("data".to_string(), UserData);

		Entries.insert("updatedAt".to_string(), json!(UpdatedAt));

		let Body = Hosted::Persistence::Codec::Encode(
			Hosted::Persistence::Schema_Registry::Resolve(SnapshotPath::Schema),
			&Entries,
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"sync snapshot serialisation failed: {Error}"
				),
			}
		})?;

		if Body.len() > MaxSnapshotBytes::Const {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"sync snapshot {} bytes exceeds the {} byte limit",
					Body.len(),
					MaxSnapshotBytes::Const
				),
			});
		}

		Persistence_Store.Save(&Entries).map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"sync snapshot {} not replaced: {Error}",
					Target.display()
				),
			}
		})?;

		dev_log!(
			"workingcopy",
			"[SyncProvider] PushUserData wrote {} bytes to {}",
			Body.len(),
			Target.display()
		);

		Ok(())
	}

	/// Reads the last pushed user-data snapshot, or `Value::Null` when none
	/// exists.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the sync file is unreadable, is not JSON, or
	/// violates the `sync-userdata` schema.
	async fn PullUserData(&self) -> Result<Value, Error_Common::ErrorCommon> {
		let Target = SnapshotPath::Fn();

		let Persistence_Store = Hosted::Persistence::Store::Store::Open(
			&Target,
			Hosted::Persistence::Options::Options::New(SnapshotPath::Schema),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"sync snapshot {} unavailable: {Error}",
					Target.display()
				),
			}
		})?;

		let Loaded = match Persistence_Store.Load() {
			Ok(Loaded) => Loaded,

			Err(Error) => {
				return Err(Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"sync snapshot {} unreadable: {Error}",
						Target.display()
					),
				});
			},
		};

		if Loaded.Missing {
			dev_log!(
				"workingcopy",
				"[SyncProvider] PullUserData: no snapshot at {}",
				Target.display()
			);

			return Store::Foundation::Discard::Ack_With::Fn::<
				Error_Common::ErrorCommon,
			>(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Environment:SynchronizationProvider",
				),
			);
		}

		let UpdatedAt = Loaded
			.Record
			.Entries
			.get("updatedAt")
			.and_then(Value::as_f64)
			.unwrap_or(0.0);

		let Data = Loaded
			.Record
			.Entries
			.get("data")
			.filter(|Data| Data.is_object())
			.cloned()
			.unwrap_or(Value::Null);

		dev_log!(
			"workingcopy",
			"[SyncProvider] PullUserData read typed record from {} \
			 (updatedAt={})",
			Target.display(),
			UpdatedAt
		);

		Ok(Data)
	}
}

/// MaxSnapshotBytes.
pub mod MaxSnapshotBytes;

/// SnapshotPath.
pub mod SnapshotPath;

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	Synchronization,
	Synchronization::ProjectSynchronization as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
