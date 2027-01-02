//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync: user data sync channels
//!
//! ## Contract
//!
//! - Settings Sync is the stock workbench user-data-sync flow. The desktop
//!   workbench registers its shared-process channel clients (`userDataSync`,
//!   `userDataSyncAccount`, `userDataSyncStoreManagement`, `userDataAutoSync`,
//!   `userDataSyncMachines`, `IUserDataSyncResourceProviderService`) against
//!   the renderer loopback that Rest's `Rewrite/Polyfill/IPCRenderer.ts`
//!   serves; Mountain answers those channel methods here. The upstream
//!   shared-process `IUserDataSyncService` engine runs only in the stock
//!   desktop shared process, which Land does not host; browser and web-server
//!   variants host the engine in the renderer and contact the store protocol
//!   directly. This handler never reimplements merge or sync semantics
//!   (task-45: stock remains the semantic owner).
//! - `StoreRoot`, `StoreRecord`, `State`, `LocalData`, `Operations` and
//!   `ManualSync` own the Land sync-store backend: the store root
//!   (`<FiddeeRoot>/sync/store` or `LAND_SYNC_STORE_URL`), the store protocol
//!   record (`Hosted::Persistence` schema `land-sync-store`: `resources`,
//!   `collections`, `session`, `version`), the shared-process state (store,
//!   account, machines, operations, auto-sync), the local version record
//!   (`<FiddeeRoot>/sync/local.json`, schema `land-sync-local`) and the manual
//!   sync operations. The store URL is `fiddee://sync-store`
//!   (`StoreRoot::Scheme::Const`), matching `Element/Sky/Public/product.json`
//!   `configurationSync.store.url`.
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   user data sync family:
//!   - `userDataSync:_getInitialData` → `["idle", [], lastSyncTime]` with a
//!     usable store and `["uninitialized", [], null]` without one (the upstream
//!     no-store `SyncStatus`; never `"idle"` without a store);
//!   - `resolveContent` → stored local content or `null`;
//!     `hasPreviouslySynced`/`hasLocalData` → booleans from the persisted state
//!     and local record;
//!   - `accept`/`replace`/`reset`/`resetRemote`/`resetLocal`/
//!     `cleanUpRemoteData`/`getRemoteActivityData`/`extractActivityData`/
//!     `createManualSyncTask`/`manualSync/*` → the store-backed operations
//!     (`Operations`/`ManualSync`); each returns `Err` naming the method when
//!     no usable store is configured, so nothing is acknowledged as success
//!     (mechanism: `State::RequireStore::Fn`);
//!   - `userDataSyncAccount:_getInitialData`/`getAccount` → the persisted
//!     account or `null`; `updateAccount` → persists or clears the account;
//!   - `userDataSyncStoreManagement:_getInitialData`/
//!     `getPreviousUserDataSyncStore` → `null`; `switch` → refuses when
//!     `canSwitch` is false, accepts the store's own type otherwise;
//!   - `userDataAutoSync:triggerSync` → the upstream disabled no-op `null` when
//!     auto-sync is off or there is no account (no sync task is scheduled and
//!     no status event fires), else a store-backed sync trigger; `turnOn` →
//!     requires a usable store; `turnOff` → clears enablement, removes the
//!     machine when an account exists and resets locally (or remotely when
//!     `everywhere` is true);
//!   - `userDataSyncMachines:*` → the machine registry (`[]` when none);
//!   - `IUserDataSyncResourceProviderService` list getters → `[]` (remote
//!     profiles come from the store `profiles` resource), `getMachineId` →
//!     handle machine or `null`, `resolveContent` → local content or `null`;
//!   - unknown commands under these prefixes return `None` (the dispatcher
//!     reports `Method not found`); the non-upstream `userDataSync:pull`,
//!     `turnOn` and `turnOff` commands are not answered.
//! - `MUST` report the no-store state rather than inventing sync data, accounts
//!   or machine registrations.
//! - `MUST NOT` acknowledge a state-changing sync operation as success without
//!   a usable store: a store-less host answers `Err` so the workbench surfaces
//!   a failure instead of showing sync as enabled, merged or reset (mechanism:
//!   `State::RequireStore::Fn` -> `Err`).
//!
//! ## Limits
//!
//! - The sync engine (merge, conflicts, version resolution) is the upstream
//!   stock engine, not reimplemented here: desktop shells have no hosted shared
//!   process for it and browser/Node shells host it in the renderer, which
//!   cannot reach Mountain's local-directory store protocol over HTTP yet. The
//!   Land store backend serves the desktop shared-process channel surface; a
//!   shell that actually syncs through the stock engine needs the store served
//!   at its `configurationSync.store.url` (deferred transport work, task-57
//!   RESULT).
//! - The upstream `userDataSync` channel's `listen` events
//!   (`onDidChangeStatus`, `onDidChangeConflicts`, `onDidChangeLocal`,
//!   `onDidChangeLastSyncTime`, `onSyncErrors`, `onDidResetLocal`,
//!   `onDidResetRemote`) are not pushed on the Rest loopback (it serves
//!   request/reply frames only): state changes are read back by the next state
//!   read and by the workbench's own triggers.
//! - Arguments are validated per operation; unknown extra arguments are ignored
//!   like the upstream channel client sends them.

/// Refuses a sync operation because no sync store is configured.
pub(crate) fn Refuse(Method: &str) -> Result<Value, String> {
	Err(format!(
		"Settings Sync is unavailable in Land: {Method} requires a configured sync store (configurationSync.store) and account; nothing was changed"
	))
}

/// Dispatches one user-data-sync-family command, or `None` when unknown.
pub fn Route(
	Command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	if Command.starts_with("userDataSync:manualSync/") {
		return Some(ManualSync::Dispatch::Fn(Command, Arguments));
	}

	match Command {
		"userDataSync:_getInitialData" => {
			Some(Ok(Operations::InitialData::Fn()))
		},

		"userDataSync:resolveContent" => {
			Some(Operations::ResolveContent::Fn(Arguments))
		},

		"userDataSync:hasPreviouslySynced" => {
			Some(Ok(json!(Operations::HasPreviouslySynced::Fn())))
		},

		"userDataSync:hasLocalData" => {
			Some(Ok(json!(Operations::HasLocalData::Fn())))
		},

		"userDataSync:accept" => Some(Operations::Accept::Fn(Arguments)),

		"userDataSync:replace" => Some(Operations::Replace::Fn(Arguments)),

		"userDataSync:reset" => Some(Operations::Reset::Fn()),

		"userDataSync:resetRemote" => Some(Operations::ResetRemote::Fn()),

		"userDataSync:resetLocal" => Some(Operations::ResetLocal::Fn()),

		"userDataSync:cleanUpRemoteData" => {
			Some(Operations::CleanUpRemoteData::Fn())
		},

		"userDataSync:getRemoteActivityData" => {
			Some(Operations::GetRemoteActivityData::Fn(Arguments))
		},

		"userDataSync:extractActivityData" => {
			Some(Operations::ExtractActivityData::Fn(Arguments))
		},

		"userDataSync:createManualSyncTask" => Some(ManualSync::Create::Fn()),

		"userDataSync:stop" => Some(Ok(Value::Null)),

		"userDataSyncAccount:_getInitialData"
		| "userDataSyncAccount:getAccount" => Some(Ok(State::AccountOf::Fn())),

		"userDataSyncAccount:updateAccount" => {
			Some(Operations::UpdateAccount::Fn(Arguments))
		},

		"userDataSyncStoreManagement:_getInitialData" => Some(Ok(Value::Null)),

		"userDataSyncStoreManagement:switch" => {
			Some(Operations::SwitchStore::Fn(Arguments))
		},

		"userDataSyncStoreManagement:getPreviousUserDataSyncStore" => {
			Some(Ok(Value::Null))
		},

		// Upstream's `UserDataAutoSyncService.triggerSync` returns immediately
		// when auto-sync is not enabled or no account exists; with a store and
		// an account it runs one sync task against the store.
		"userDataAutoSync:triggerSync" => {
			Some(Operations::TriggerSync::Fn(Arguments))
		},

		"userDataAutoSync:turnOn" => Some(Operations::AutoSyncTurnOn::Fn()),

		"userDataAutoSync:turnOff" => {
			Some(Operations::AutoSyncTurnOff::Fn(Arguments))
		},

		"userDataSyncMachines:getMachines" => {
			Some(Ok(Operations::Machines::Fn()))
		},

		"userDataSyncMachines:addCurrentMachine" => {
			Some(Operations::AddCurrentMachine::Fn())
		},

		"userDataSyncMachines:removeCurrentMachine" => {
			Some(Operations::RemoveCurrentMachine::Fn())
		},

		"userDataSyncMachines:renameMachine" => {
			Some(Operations::RenameMachine::Fn(Arguments))
		},

		"userDataSyncMachines:setEnablements" => {
			Some(Operations::SetEnablements::Fn(Arguments))
		},

		"IUserDataSyncResourceProviderService:getRemoteSyncedProfiles" => {
			Some(Operations::RemoteSyncedProfiles::Fn())
		},

		"IUserDataSyncResourceProviderService:getLocalSyncedProfiles"
		| "IUserDataSyncResourceProviderService:getRemoteSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getLocalSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getAssociatedResources"
		| "IUserDataSyncResourceProviderService:getLocalSyncedMachines" => {
			Some(Ok(json!([])))
		},

		"IUserDataSyncResourceProviderService:getMachineId" => {
			Some(Operations::MachineIDOf::Fn(Arguments))
		},

		"IUserDataSyncResourceProviderService:resolveContent" => {
			Some(Operations::ResolveContent::Fn(Arguments))
		},

		_ => None,
	}
}

/// The Land sync store root.
pub mod StoreRoot;

/// The Land sync store record opener.
pub mod StoreRecord;

/// The shared-process sync state.
pub mod State;

/// The local version record.
pub mod LocalData;

/// The sync channel operations.
pub mod Operations;

/// The manual sync operations.
pub mod ManualSync;

#[cfg(test)]
mod Test {
	/// Without a usable store the initial state is the upstream uninitialized
	/// state, never "idle".
	#[test]
	fn UserDataSync_Reports_Uninitialized_When_No_Store() {
		let Saved = Hosted::Environment::Read::String("LAND_SYNC_STORE_URL");

		std::env::remove_var("LAND_SYNC_STORE_URL");

		assert_eq!(
			Route("userDataSync:_getInitialData", &[])
				.expect("initial arm")
				.unwrap(),
			json!(["uninitialized", [], null])
		);

		assert_eq!(
			Route("userDataSync:hasPreviouslySynced", &[])
				.expect("synced arm")
				.unwrap(),
			json!(false)
		);

		assert_eq!(
			Route("userDataSync:hasLocalData", &[])
				.expect("local data arm")
				.unwrap(),
			json!(false)
		);

		assert_eq!(
			Route("userDataSyncAccount:_getInitialData", &[])
				.expect("account initial arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("userDataSyncStoreManagement:_getInitialData", &[])
				.expect("store arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("userDataSyncMachines:getMachines", &[])
				.expect("machines arm")
				.unwrap(),
			json!([])
		);

		assert!(Route("userDataSync:unknown", &[]).is_none());

		if let Some(Saved) = Saved {
			std::env::set_var("LAND_SYNC_STORE_URL", Saved);
		}
	}

	/// Store operations refuse a missing store instead of acknowledging
	/// success.
	#[test]
	fn Store_Operations_Refuse_Without_A_Store() {
		let Saved = Hosted::Environment::Read::String("LAND_SYNC_STORE_URL");

		std::env::remove_var("LAND_SYNC_STORE_URL");

		for Command in [
			"userDataSync:accept",
			"userDataSync:replace",
			"userDataSync:reset",
			"userDataSync:resetRemote",
			"userDataSync:resetLocal",
			"userDataSync:cleanUpRemoteData",
			"userDataSync:getRemoteActivityData",
			"userDataSync:extractActivityData",
			"userDataSync:createManualSyncTask",
			"userDataSync:manualSync/merge",
			"userDataSync:manualSync/apply",
			"userDataSync:manualSync/stop",
			"userDataSync:manualSync/dispose",
			"userDataSyncAccount:updateAccount",
			"userDataSyncStoreManagement:switch",
			"userDataAutoSync:turnOn",
			"userDataSyncMachines:addCurrentMachine",
			"userDataSyncMachines:removeCurrentMachine",
			"userDataSyncMachines:renameMachine",
			"userDataSyncMachines:setEnablements",
		] {
			let Outcome = Route(Command, &[json!({})])
				.unwrap_or_else(|| panic!("{Command} must be routed"));

			let Error = Outcome.err().unwrap_or_else(|| {
				panic!("{Command} must be refused, not acknowledged")
			});

			assert!(
				Error.contains("store is not configured")
					|| Error.contains("requires a configured Land sync store"),
				"{Command} refusal must name the missing store: {Error}"
			);
		}

		if let Some(Saved) = Saved {
			std::env::set_var("LAND_SYNC_STORE_URL", Saved);
		}
	}

	/// Auto-sync triggers and disabled turn-off are the same no-ops upstream
	/// resolves when auto-sync is off or no account exists; they never claim a
	/// sync ran or that sync was enabled.
	#[test]
	fn UserDataAutoSync_Disabled_Noops() {
		let Saved = Hosted::Environment::Read::String("LAND_SYNC_STORE_URL");

		std::env::remove_var("LAND_SYNC_STORE_URL");

		assert_eq!(
			Route("userDataAutoSync:triggerSync", &[json!(["settingsEditor"])])
				.expect("trigger arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("userDataAutoSync:turnOff", &[json!(false)])
				.expect("turnOff arm")
				.unwrap(),
			Value::Null
		);

		assert!(
			Route("userDataAutoSync:turnOn", &[]).expect("turnOn arm").is_err()
		);

		if let Some(Saved) = Saved {
			std::env::set_var("LAND_SYNC_STORE_URL", Saved);
		}
	}

	/// The removed non-upstream commands fail loudly as unknown methods rather
	/// than silently acknowledging a no-op.
	#[test]
	fn UserDataSync_Removed_Commands_Are_Unknown() {
		for Command in
			["userDataSync:pull", "userDataSync:turnOn", "userDataSync:turnOff"]
		{
			assert!(
				Route(Command, &[]).is_none(),
				"{Command} must not be answered by the sync handler"
			);
		}
	}

	/// The store root is the Land product's advertised store URL spelling.
	#[test]
	fn StoreRoot_Names_The_Land_Store() {
		assert!(StoreRoot::IsLandStore::Fn(StoreRoot::Scheme::Const));

		assert!(StoreRoot::IsLandStore::Fn("FIDDEE://sync-store/"));

		assert!(!StoreRoot::IsLandStore::Fn("https://example.com/sync"));
	}

	use super::*;
}

use serde_json::{Value, json};
