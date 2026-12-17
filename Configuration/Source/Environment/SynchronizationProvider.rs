//! # Mountain::Environment::SynchronizationProvider
//!
//! ## What this is
//!
//! Stub `Synchronization::Provider::Trait` for `MountainEnvironment`:
//! `PushUserData` and `PullUserData` log a warning and return success/null
//! without contacting any backend; production work will integrate a cloud sync
//! service with conflict resolution (Latest Wins, Local Wins, Remote Wins,
//! Manual, Three-way Merge).
//!
//! ## What it refuses
//!
//! - Any actual synchronisation: both operations are no-ops.

use CommonLibrary::{
	Error::Common,
	Synchronization,
	Synchronization::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::Value;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

// TODO: backend integration (Firebase / Supabase / custom), OAuth/API-key auth,
// offline queue + exponential-backoff retry, conflict detection + version
// vectors, sync scheduling (manual / immediate / interval / on-wifi),
// progress tracking + cancellation, selective sync, data versioning + rollback,
// client-side encryption, device management, incremental delta sync, chunked
// uploads for large files, rate-limit throttling, health checks + failover.
#[async_trait]
impl Synchronization::Provider::Trait for MountainEnvironment {
	async fn PushUserData(&self, _UserData:Value) -> Result<(), Common::Enum> {
		dev_log!(
			"workingcopy",
			"warn: [SyncProvider] PushUserData is not implemented."
		);

		// A real implementation would connect to a settings sync service,
		// authenticate, and upload the user data payload.
		Ok(())
	}

	async fn PullUserData(&self) -> Result<Value, Common::Enum> {
		dev_log!(
			"workingcopy",
			"warn: [SyncProvider] PullUserData is not implemented."
		);

		// A real implementation would connect to a settings sync service,
		// authenticate, and download the latest user data snapshot.
		Ok(Value::Null)
	}
}
