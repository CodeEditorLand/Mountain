//! # Mountain::Environment::SynchronizationProvider
//!
//! ## What this is
//!
//! Local `Synchronization::Trait` for `MountainEnvironment`: `PushUserData`
//! writes the user-data snapshot to `~/.fcd/sync/userdata.json` through a
//! temp file and rename, wrapped in an envelope carrying the push time;
//! `PullUserData` reads the last snapshot, answering `null` when nothing has
//! been pushed yet.
//!
//! ## Why it exists
//!
//! Settings Sync used to warn and discard every push, so turning sync on
//! reported success while nothing was kept and a pull always answered null.
//! A local snapshot makes the contract honest: what was pushed is what a
//! later pull returns, on this machine.
//!
//! ## What it refuses
//!
//! - A snapshot that is not a JSON object or an unreadable sync file: an
//!   `IPCError` naming the path, never a silently discarded push.

use std::path::PathBuf;

use Common::{
	Error::Common,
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
	async fn PushUserData(&self, UserData:Value) -> Result<(), Common::Enum> {
		if !UserData.is_object() {
			return Err(Common::Enum::IPCError {
				Description:String::from(
					"PushUserData expects a JSON object payload",
				),
			});
		}

		let Target = SnapshotPath();

		let Directory = Target
			.parent()
			.map(PathBuf::from)
			.ok_or_else(|| Common::Enum::IPCError {
				Description:String::from(
					"sync snapshot path has no parent directory",
				),
			})?;

		tokio::fs::create_dir_all(&Directory)
			.await
			.map_err(|Error| Common::Enum::IPCError {
				Description:format!(
					"sync directory {} unavailable: {Error}",
					Directory.display()
				),
			})?;

		let Envelope = json!({
			"updatedAt": crate::ExtensionManagement::Gallery::Now_Seconds(),
			"data": UserData,
		});

		let Body =
			serde_json::to_vec_pretty(&Envelope).map_err(|Error| {
				Common::Enum::IPCError {
					Description:format!(
						"sync snapshot serialisation failed: {Error}"
					),
				}
			})?;

		let Staging = Target.with_extension("json.tmp");

		tokio::fs::write(&Staging, &Body)
			.await
			.map_err(|Error| Common::Enum::IPCError {
				Description:format!(
					"sync staging file {} unwritable: {Error}",
					Staging.display()
				),
			})?;

		tokio::fs::rename(&Staging, &Target)
			.await
			.map_err(|Error| Common::Enum::IPCError {
				Description:format!(
					"sync snapshot {} not replaced: {Error}",
					Target.display()
				),
			})?;

		dev_log!(
			"workingcopy",
			"[SyncProvider] PushUserData wrote {} bytes to {}",
			Body.len(),
			Target.display()
		);

		Ok(())
	}

	async fn PullUserData(&self) -> Result<Value, Common::Enum> {
		let Target = SnapshotPath();

		let Body = match tokio::fs::read(&Target).await {
			Ok(Body) => Body,

			Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {
				dev_log!(
					"workingcopy",
					"[SyncProvider] PullUserData: no snapshot at {}",
					Target.display()
				);

				return Ok(Value::Null);
			},

			Err(Error) => {
				return Err(Common::Enum::IPCError {
					Description:format!(
						"sync snapshot {} unreadable: {Error}",
						Target.display()
					),
				});
			},
		};

		let Envelope:Value =
			serde_json::from_slice(&Body).map_err(|Error| {
				Common::Enum::IPCError {
					Description:format!(
						"sync snapshot {} is not JSON: {Error}",
						Target.display()
					),
				}
			})?;

		let Data = Envelope.get("data").cloned().ok_or_else(|| {
			Common::Enum::IPCError {
				Description:format!(
					"sync snapshot {} has no data field",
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

		Ok(Data)
	}
}
