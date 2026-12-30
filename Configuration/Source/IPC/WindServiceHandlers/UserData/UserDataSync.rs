//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync: user data sync channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   user data sync family with the no-provider state:
//!   - `userDataSync:_getInitialData` → `["idle", [], null]` (the upstream
//!     `SyncStatus` wire values are strings; `"idle"` with no conflicts and no
//!     last sync time is the truthful no-provider state);
//!   - `resolveContent` → `null`; `hasPreviouslySynced`/`hasLocalData` →
//!     `false`;
//!   - `accept`/`replace`/`reset`/`resetRemote`/`resetLocal`/
//!     `cleanUpRemoteData`/`getRemoteActivityData`/`extractActivityData`/
//!     `createManualSyncTask`/`pull`/`turnOn` → `Err` naming the method and
//!     stating that no sync provider, store account or token exists, so nothing
//!     was changed;
//!   - `stop`/`turnOff` → ack `null` (idempotent no-op: no sync is running);
//!   - `userDataSyncAccount:_getInitialData` → `null` (no signed-in account);
//!     `updateAccount` → `Err`;
//!   - `userDataSyncStoreManagement:_getInitialData` → `null`;
//!     `switch`/`getPreviousUserDataSyncStore` → `Err`;
//!   - `userDataAutoSync:triggerSync` → ack `null` (upstream's auto-sync
//!     service resolves a trigger as a no-op when auto-sync is disabled or no
//!     account exists, so a provider-less host schedules nothing and changes no
//!     state); `turnOn` → `Err`; `turnOff` → ack;
//!   - `userDataSyncMachines:getMachines` → `[]`; `addCurrentMachine`/
//!     `removeCurrentMachine`/`renameMachine`/`setEnablements` → `Err`;
//!   - `IUserDataSyncResourceProviderService` list getters → `[]`,
//!     `getMachineId`/`resolveContent` → `null`;
//!   - unknown commands under these prefixes return `None`.
//! - `MUST` report the no-account/no-provider state rather than inventing sync
//!   data, accounts or machine registrations.
//! - `MUST NOT` acknowledge a state-changing sync operation as success: a
//!   provider-less host answers `Err` so the workbench surfaces a failure
//!   instead of showing sync as enabled, merged or reset (mechanism: `Refuse`).
//!   `triggerSync` is not a state change: upstream's `UserDataAutoSyncService`
//!   resolves it immediately when auto-sync is disabled or no account exists,
//!   so acknowledging it as a no-op neither enables sync nor claims data moved.
//!
//! ## Limits
//!
//! - Does not contact any sync store, sign in an account, persist machines or
//!   keep sync state. Real sync needs a host for the upstream shared-process
//!   services (`IUserDataSyncStoreService`, `IUserDataSyncAccountService`,
//!   `IUserDataSyncService`, `IUserDataSyncMachinesService`,
//!   `IUserDataAutoSyncService`, `IUserDataSyncResourceProviderService`) plus
//!   an account token; Mountain has none of those yet.
//! - The upstream `userDataSync` channel's `listen` events
//!   (`onDidChangeStatus`, `onDidChangeConflicts`, `onDidChangeLocal`,
//!   `onDidChangeLastSyncTime`, `onSyncErrors`, `onDidResetLocal`,
//!   `onDidResetRemote`) are not emitted: no state ever changes here.
//! - Arguments are ignored.

/// Refuses a state-changing or sync operation that needs a provider.
fn Refuse(Method:&str) -> Option<Result<Value, String>> {
	Some(Err(format!(
		"UserDataSync: {Method} is unavailable: Land has no sync provider, \
		 store account or token, so nothing was changed"
	)))
}

/// Dispatches one user-data-sync-family command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"userDataSync:_getInitialData" => Some(Ok(json!(["idle", [], null]))),

		"userDataSync:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:ResolveContent",
				),
			))
		},

		"userDataSync:hasPreviouslySynced" | "userDataSync:hasLocalData" => {
			Some(Ok(json!(false)))
		},

		"userDataSync:accept" => Refuse("accept"),

		"userDataSync:replace" => Refuse("replace"),

		"userDataSync:reset" => Refuse("reset"),

		"userDataSync:resetRemote" => Refuse("resetRemote"),

		"userDataSync:resetLocal" => Refuse("resetLocal"),

		"userDataSync:cleanUpRemoteData" => Refuse("cleanUpRemoteData"),

		"userDataSync:getRemoteActivityData" => Refuse("getRemoteActivityData"),

		"userDataSync:extractActivityData" => Refuse("extractActivityData"),

		"userDataSync:createManualSyncTask" => Refuse("createManualSyncTask"),

		"userDataSync:pull" => Refuse("pull"),

		"userDataSync:turnOn" => Refuse("turnOn"),

		"userDataSync:stop" | "userDataSync:turnOff" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:Stop",
				),
			))
		},

		"userDataSyncAccount:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:AccountInitialData",
				),
			))
		},

		"userDataSyncAccount:getAccount" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:AccountGetAccount",
				),
			))
		},

		"userDataSyncAccount:updateAccount" => Refuse("updateAccount"),

		"userDataSyncStoreManagement:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:StoreManagementInitialData",
				),
			))
		},

		"userDataSyncStoreManagement:switch" => Refuse("switch"),

		"userDataSyncStoreManagement:getPreviousUserDataSyncStore" => {
			Refuse("getPreviousUserDataSyncStore")
		},

		// Upstream's `UserDataAutoSyncService.triggerSync` returns immediately
		// when auto-sync is not enabled or no account exists (no sync task is
		// scheduled and no status/conflict event fires). Resolve as that same
		// disabled no-op instead of rejecting fire-and-forget workbench
		// triggers (`userDataSyncTrigger`, focus/open events) during boot.
		"userDataAutoSync:triggerSync" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:AutoSyncTrigger",
				),
			))
		},

		"userDataAutoSync:turnOn" => Refuse("turnOn"),

		"userDataAutoSync:turnOff" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:AutoSyncTurnOff",
				),
			))
		},

		"userDataSyncMachines:getMachines" => Some(Ok(json!([]))),

		"userDataSyncMachines:addCurrentMachine" => Refuse("addCurrentMachine"),

		"userDataSyncMachines:removeCurrentMachine" => {
			Refuse("removeCurrentMachine")
		},

		"userDataSyncMachines:renameMachine" => Refuse("renameMachine"),

		"userDataSyncMachines:setEnablements" => Refuse("setEnablements"),

		"IUserDataSyncResourceProviderService:getRemoteSyncedProfiles"
		| "IUserDataSyncResourceProviderService:getLocalSyncedProfiles"
		| "IUserDataSyncResourceProviderService:getRemoteSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getLocalSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getAssociatedResources"
		| "IUserDataSyncResourceProviderService:getLocalSyncedMachines" => {
			Some(Ok(json!([])))
		},

		"IUserDataSyncResourceProviderService:getMachineId" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:MachineID",
				),
			))
		},

		"IUserDataSyncResourceProviderService:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserData:ResourceProviderResolveContent",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn UserDataSync_Reports_No_Provider() {
		assert_eq!(
			Route("userDataSync:_getInitialData", &[])
				.expect("initial arm")
				.unwrap(),
			json!(["idle", [], null])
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
			Route("userDataSync:resolveContent", &[])
				.expect("resolve arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("userDataSyncAccount:_getInitialData", &[])
				.expect("account initial arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("userDataSyncAccount:getAccount", &[])
				.expect("account arm")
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

		assert_eq!(
			Route(
				"IUserDataSyncResourceProviderService:getLocalSyncedProfiles",
				&[]
			)
			.expect("provider arm")
			.unwrap(),
			json!([])
		);

		assert_eq!(
			Route("IUserDataSyncResourceProviderService:getMachineId", &[])
				.expect("machine id arm")
				.unwrap(),
			Value::Null
		);

		assert_eq!(
			Route("IUserDataSyncResourceProviderService:resolveContent", &[])
				.expect("provider resolve arm")
				.unwrap(),
			Value::Null
		);

		assert!(Route("userDataSync:unknown", &[]).is_none());

		assert!(Route("userDataSyncAccount:unknown", &[]).is_none());
	}

	/// State-changing and sync operations are refused rather than acknowledged
	/// as success when no provider exists.
	#[test]
	fn UserDataSync_Refuses_Provider_Operations() {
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
			"userDataSync:pull",
			"userDataSync:turnOn",
			"userDataSyncAccount:updateAccount",
			"userDataSyncStoreManagement:switch",
			"userDataSyncStoreManagement:getPreviousUserDataSyncStore",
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
				Error.contains("no sync provider"),
				"{Command} refusal must name the missing provider: {Error}"
			);
		}
	}

	/// Auto-sync triggers are the same disabled no-op upstream resolves when
	/// auto-sync is off or no account exists; they never claim a sync ran.
	#[test]
	fn UserDataAutoSync_Trigger_Is_Noop_When_Disabled() {
		assert_eq!(
			Route("userDataAutoSync:triggerSync", &[json!(["settingsEditor"])])
				.expect("trigger arm")
				.unwrap(),
			Value::Null
		);

		assert!(
			Route("userDataAutoSync:turnOn", &[]).expect("turnOn arm").is_err()
		);
	}

	/// Turning sync off or stopping it is an idempotent no-op when nothing
	/// runs.
	#[test]
	fn UserDataSync_Accepts_Stop_When_Nothing_Runs() {
		for Command in [
			"userDataSync:stop",
			"userDataSync:turnOff",
			"userDataAutoSync:turnOff",
		] {
			assert_eq!(
				Route(Command, &[]).expect("stop arm").unwrap(),
				Value::Null,
				"{Command} must stay an idempotent no-op"
			);
		}
	}

	use super::*;
}

use serde_json::{Value, json};
