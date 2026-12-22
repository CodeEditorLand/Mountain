//! # LibraryMountain::Environment::SynchronizationProvider: local user-data snapshot sync
//!
//! ## Contract
//!
//! - `PushUserData(<UserData>) -> Result<(), Error_Common::Enum>`: requires a
//!   JSON object, writes `{ data, updatedAt }` to
//!   `<FiddeeRoot>/sync/userdata.json`, and stages through `userdata.json.tmp`
//!   before renaming over the target.
//! - `PullUserData() -> Result<Value, Error_Common::Enum>`: reads the envelope
//!   and returns its `data` field; returns `Ok(Value::Null)` when the file does
//!   not exist.
//! - `MUST` write the snapshot atomically via a staging file and rename
//!   (mechanism: `tokio::fs::rename`).
//! - Refuses a non-object payload, an unreadable sync file, invalid JSON or a
//!   missing `data` field with `Error_Common::Enum::IPCError` naming the path
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Local machine only; no remote sync.
//! - `PushUserData` stores the payload with no size limit and no validation
//!   beyond `is_object()`.
//! - `PullUserData` does not inspect `updatedAt`.
//! - A staging file left behind by a failed rename is not cleaned up.
//!
//! Because: Settings Sync needs a durable local snapshot so a push is not
//! discarded and a later pull returns what was pushed.

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	Synchronization,
	Synchronization::Trait as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;

/// The sync directory and the one snapshot file inside it.
fn SnapshotPath() -> PathBuf {

	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("sync")
		.join("userdata.json")
}

#[async_trait]
impl Synchronization::Trait for MountainEnvironment {

	/// Writes the user-data snapshot to the local sync file.
	///
	/// # Errors
	///
	/// Returns `IPCError` when `UserData` is not an object, or when the sync
	/// directory, staging write or rename fails.
	async fn PushUserData(
		&self,

		UserData:Value,
	) -> Result<(), Error_Common::Enum> {
		if !UserData.is_object() {
			return Err(Error_Common::Enum::IPCError {
				Description:String::from(
					"PushUserData expects a JSON object payload",
				),
			});
		}

		let Target = SnapshotPath();

		let Directory =
			Target.parent().map(PathBuf::from).ok_or_else(|| {
				Error_Common::Enum::IPCError {
					Description:String::from(
						"sync snapshot path has no parent directory",
					),
				}
			})?;

		tokio::fs::create_dir_all(&Directory).await.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"sync directory {} unavailable: {Error}",

					Directory.display()
				),
			}
		})?;

		let Envelope = json!({
			"data": UserData,
			"updatedAt": crate::ExtensionManagement::Gallery::Now_Seconds(),
		});

		let Body = serde_json::to_vec_pretty(&Envelope).map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"sync snapshot serialisation failed: {Error}"
				),
			}
		})?;

		let Staging = Target.with_extension("json.tmp");

		tokio::fs::write(&Staging, &Body).await.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"sync staging file {} unwritable: {Error}",

					Staging.display()
				),
			}
		})?;

		tokio::fs::rename(&Staging, &Target).await.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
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
	/// Returns `IPCError` when the sync file is unreadable, is not JSON, or has
	/// no `data` field.
	async fn PullUserData(&self) -> Result<Value, Error_Common::Enum> {
		let Target = SnapshotPath();

		let Body = match tokio::fs::read(&Target).await {
			Ok(Body) => Body,

			Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {
				dev_log!(
					"workingcopy",

					"[SyncProvider] PullUserData: no snapshot at {}",

					Target.display()
				);

				return Store::Discard::Ack_With::<Error_Common::Enum>(
					Store::Discard::Reason::New(
						"Environment:SynchronizationProvider",
					),
				);
			},

			Err(Error) => {
				return Err(Error_Common::Enum::IPCError {
					Description:format!(
						"sync snapshot {} unreadable: {Error}",

						Target.display()
					),
				});
			},
		};

		let Envelope:Value =
			serde_json::from_slice(&Body).map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"sync snapshot {} is not JSON: {Error}",

						Target.display()
					),
				}
			})?;

		dev_log!(
			"workingcopy",

			"[SyncProvider] PullUserData read {} bytes from {}",

			Body.len(),

			Target.display()
		);

		Ok(Envelope.get("data").cloned().ok_or_else(|| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"sync snapshot {} has no data field",

					Target.display()
				),
			}
		})?)
	}
}
