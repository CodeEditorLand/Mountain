//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync: user data sync channels
//!
//! ## Contract
//!
//! - Settings Sync is explicitly disabled in Land: `Element/Sky/Public/product.json`
//!   sets `"configurationSync.store": null`, so the stock workbench has no
//!   sync store and registers no sync UI, and this handler owns the disabled
//!   channel responses. The workbench capability cell
//!   (`Element/Sky/Source/Shell/RouteShell/Derive/WorkbenchCapabilityOf.ts`)
//!   reports the same truthful `SettingsSync: Disabled` cell with this reason;
//!   the stock flow is enabled at product/config/capability level, and the
//!   missing backend pieces are the sync store and the desktop shared-process
//!   sync engine host (follow-up: host the upstream shared-process
//!   `IUserDataSyncService` services; do not reimplement their merge semantics).
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   user data sync family with the disabled no-store state:
//!   - `userDataSync:_getInitialData` → `["uninitialized", [], null]` (the
//!     upstream `SyncStatus.Uninitialized` state a no-store
//!     `UserDataSyncService` reports; never `"idle"`, which would claim sync
//!     is ready and also un-hide the welcome walkthrough's sync steps, whose
//!     `when: syncStatus != uninitialized` guards read this status);
//!   - `resolveContent` → `null`; `hasPreviouslySynced`/`hasLocalData` →
//!     `false`;
//!   - `accept`/`replace`/`reset`/`resetRemote`/`resetLocal`/
//!     `cleanUpRemoteData`/`getRemoteActivityData`/`extractActivityData`/
//!     `createManualSyncTask`/`manualSync/*` → `Err` naming the method and
//!     stating that Settings Sync is disabled because no sync store, account
//!     or token is configured, so nothing was changed (mechanism: `Refuse`);
//!   - `userDataSyncAccount:_getInitialData`/`getAccount` → `null`;
//!     `updateAccount` → `Err`;
//!   - `userDataSyncStoreManagement:_getInitialData` → `null`;
//!     `getPreviousUserDataSyncStore` → `null` (no store means no previous
//!     store); `switch` → `Err`;
//!   - `userDataAutoSync:triggerSync` → ack `null` (upstream's
//!     `UserDataAutoSyncService.triggerSync` returns immediately when auto-sync
//!     is disabled or no account exists, so a provider-less host schedules
//!     nothing and changes no state); `turnOn` → `Err`; `turnOff` → ack
//!     `null` (upstream's disabled turn-off clears enablement and local sync
//!     state and succeeds without a store);
//!   - `userDataSyncMachines:getMachines` → `[]` (no machine registrations);
//!     `addCurrentMachine`/`removeCurrentMachine`/`renameMachine`/
//!     `setEnablements` → `Err`;
//!   - `IUserDataSyncResourceProviderService` list getters → `[]`,
//!     `getMachineId`/`resolveContent` → `null`;
//!   - unknown commands under these prefixes return `None` (the dispatcher
//!     reports `Method not found`); the non-upstream `userDataSync:pull`,
//!     `turnOn`, `stop` and `turnOff` commands are not answered.
//! - `MUST` report the disabled no-store state rather than inventing sync
//!   data, accounts or machine registrations.
//! - `MUST NOT` acknowledge a state-changing sync operation as success: a
//!   disabled host answers `Err` so the workbench surfaces a failure instead
//!   of showing sync as enabled, merged or reset (mechanism: `Refuse`).
//!   `triggerSync` and `turnOff` are not state changes that claim data moved:
//!   upstream's disabled auto-sync resolves `triggerSync` immediately and
//!   `turnOff` clears enablement without a store.
//!
//! ## Limits
//!
//! - Does not contact any sync store, sign in an account, persist machines or
//!   keep sync state. Real sync needs a host for the upstream shared-process
//!   services (`IUserDataSyncStoreService`, `IUserDataSyncAccountService`,
//!   `IUserDataSyncService`, `IUserDataSyncMachinesService`,
//!   `IUserDataAutoSyncService`, `IUserDataSyncResourceProviderService`) plus
//!   an account token; Land ships none of those and deliberately disables the
//!   feature.
//! - The upstream `userDataSync` channel's `listen` events
//!   (`onDidChangeStatus`, `onDidChangeConflicts`, `onDidChangeLocal`,
//!   `onDidChangeLastSyncTime`, `onSyncErrors`, `onDidResetLocal`,
//!   `onDidResetRemote`) are not emitted: no state ever changes here.
//! - Arguments are ignored.

/// Refuses a sync operation because Settings Sync is disabled in Land.
pub(crate) fn Refuse(Method:&str) -> Result<Value, String> {
	Err(format!(
		"Settings Sync is disabled in Land: {Method} is unavailable because \
		 no sync store, account or token is configured; nothing was changed"
	))
}

/// Dispatches one user-data-sync-family command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	if Command.starts_with("userDataSync:manualSync/") {
		return Some(Refuse(Command));
	}

	match Command {
		"userDataSync:_getInitialData" => {
			Some(Ok(json!(["uninitialized", [], null])))
		},

		"userDataSync:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:ResolveContent",
				),
			))
		},

		"userDataSync:hasPreviouslySynced" | "userDataSync:hasLocalData" => {
			Some(Ok(json!(false)))
		},

		"userDataSync:accept" => Some(Refuse("accept")),

		"userDataSync:replace" => Some(Refuse("replace")),

		"userDataSync:reset" => Some(Refuse("reset")),

		"userDataSync:resetRemote" => Some(Refuse("resetRemote")),

		"userDataSync:resetLocal" => Some(Refuse("resetLocal")),

		"userDataSync:cleanUpRemoteData" => {
			Some(Refuse("cleanUpRemoteData"))
		},

		"userDataSync:getRemoteActivityData" => {
			Some(Refuse("getRemoteActivityData"))
		},

		"userDataSync:extractActivityData" => {
			Some(Refuse("extractActivityData"))
		},

		"userDataSync:createManualSyncTask" => {
			Some(Refuse("createManualSyncTask"))
		},

		"userDataSyncAccount:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:AccountInitialData",
				),
			))
		},

		"userDataSyncAccount:getAccount" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:AccountGetAccount",
				),
			))
		},

		"userDataSyncAccount:updateAccount" => {
			Some(Refuse("updateAccount"))
		},

		"userDataSyncStoreManagement:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:StoreManagementInitialData",
				),
			))
		},

		"userDataSyncStoreManagement:switch" => Some(Refuse("switch")),

		"userDataSyncStoreManagement:getPreviousUserDataSyncStore" => {
			Some(Ok(Value::Null))
		},

		// Upstream's `UserDataAutoSyncService.triggerSync` returns immediately
		// when auto-sync is not enabled or no account exists (no sync task is
		// scheduled and no status/conflict event fires). Resolve as that same
		// disabled no-op instead of rejecting fire-and-forget workbench
		// triggers (`userDataSyncTrigger`, focus/open events) during boot.
		"userDataAutoSync:triggerSync" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:AutoSyncTrigger",
				),
			))
		},

		"userDataAutoSync:turnOn" => Some(Refuse("turnOn")),

		"userDataAutoSync:turnOff" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:AutoSyncTurnOff",
				),
			))
		},

		"userDataSyncMachines:getMachines" => Some(Ok(json!([]))),

		"userDataSyncMachines:addCurrentMachine" => {
			Some(Refuse("addCurrentMachine"))
		},

		"userDataSyncMachines:removeCurrentMachine" => {
			Some(Refuse("removeCurrentMachine"))
		},

		"userDataSyncMachines:renameMachine" => {
			Some(Refuse("renameMachine"))
		},

		"userDataSyncMachines:setEnablements" => {
			Some(Refuse("setEnablements"))
		},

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
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserData:MachineID",
				),
			))
		},

		"IUserDataSyncResourceProviderService:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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
	fn UserDataSync_Reports_Uninitialized_When_Disabled() {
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
			Route(
				"userDataSyncStoreManagement:getPreviousUserDataSyncStore",
				&[]
			)
			.expect("previous store arm")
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
	/// as success when Settings Sync is disabled.
	#[test]
	fn UserDataSync_Refuses_Disabled_Operations() {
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
				Error.contains("Settings Sync is disabled"),
				"{Command} refusal must name the disabled feature: {Error}"
			);
		}
	}

	/// Auto-sync triggers and disabled turn-off are the same no-ops upstream
	/// resolves when auto-sync is off or no account exists; they never claim a
	/// sync ran or that sync was enabled.
	#[test]
	fn UserDataAutoSync_Disabled_Noops() {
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
	}

	/// The removed non-upstream commands fail loudly as unknown methods rather
	/// than silently acknowledging a no-op.
	#[test]
	fn UserDataSync_Removed_Commands_Are_Unknown() {
		for Command in [
			"userDataSync:pull",
			"userDataSync:turnOn",
			"userDataSync:stop",
			"userDataSync:turnOff",
		] {
			assert!(
				Route(Command, &[]).is_none(),
				"{Command} must not be answered by the disabled handler"
			);
		}
	}

	use super::*;
}

use serde_json::{Value, json};
