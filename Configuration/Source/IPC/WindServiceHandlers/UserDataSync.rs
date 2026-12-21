//! # Mountain::IPC::WindServiceHandlers::UserDataSync: user data sync channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   user data sync family with the no-provider state:
//!   - `userDataSync:_getInitialData` → `[0, [], null]`; `resolveContent` →
//!     `null`; `hasPreviouslySynced`/`hasLocalData` → `false`;
//!     `accept`/`replace`/`reset`/`stop`/`pull`/`turnOn`/`turnOff` ack
//!     `UserDataSync:<Method>`;
//!   - `userDataSyncAccount:_getInitialData`/`getAccount` → `null`;
//!   - `userDataSyncStoreManagement:_getInitialData` → `null`;
//!   - `userDataAutoSync:triggerSync`/`turnOn`/`turnOff` ack
//!     `UserDataAutoSync:<Method>`;
//!   - `userDataSyncMachines:getMachines` → `[]`; `addCurrentMachine`/
//!     `removeCurrentMachine`/`renameMachine`/`setEnablements` ack
//!     `UserDataSyncMachines:<Method>`;
//!   - `IUserDataSyncResourceProviderService` list getters → `[]`,
//!     `getMachineId`/`resolveContent` → `null`;
//!   - unknown commands under these prefixes return `None`.
//! - `MUST` report the no-account/no-provider state rather than inventing sync
//!   data or accounts.
//!
//! ## Limits
//!
//! - Does not contact any sync store, sign in an account or persist machines.
//! - Arguments are ignored.

use serde_json::{Value, json};

/// Dispatches one user-data-sync-family command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"userDataSync:_getInitialData" => Some(Ok(json!([0, [], null]))),

		"userDataSync:resolveContent" => Some(Ok(Value::Null)),

		"userDataSync:hasPreviouslySynced" | "userDataSync:hasLocalData" => {
			Some(Ok(json!(false)))
		},

		"userDataSync:accept" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:Accept",
			)))
		},

		"userDataSync:replace" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:Replace",
			)))
		},

		"userDataSync:reset" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:Reset",
			)))
		},

		"userDataSync:stop" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:Stop",
			)))
		},

		"userDataSync:pull" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:Pull",
			)))
		},

		"userDataSync:turnOn" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:TurnOn",
			)))
		},

		"userDataSync:turnOff" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSync:TurnOff",
			)))
		},

		"userDataSyncAccount:_getInitialData"
		| "userDataSyncAccount:getAccount" => Some(Ok(Value::Null)),

		"userDataSyncStoreManagement:_getInitialData" => Some(Ok(Value::Null)),

		"userDataAutoSync:triggerSync" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataAutoSync:TriggerSync",
			)))
		},

		"userDataAutoSync:turnOn" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataAutoSync:TurnOn",
			)))
		},

		"userDataAutoSync:turnOff" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataAutoSync:TurnOff",
			)))
		},

		"userDataSyncMachines:getMachines" => Some(Ok(json!([]))),

		"userDataSyncMachines:addCurrentMachine" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSyncMachines:AddCurrentMachine",
			)))
		},

		"userDataSyncMachines:removeCurrentMachine" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSyncMachines:RemoveCurrentMachine",
			)))
		},

		"userDataSyncMachines:renameMachine" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSyncMachines:RenameMachine",
			)))
		},

		"userDataSyncMachines:setEnablements" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UserDataSyncMachines:SetEnablements",
			)))
		},

		"IUserDataSyncResourceProviderService:getRemoteSyncedProfiles"
		| "IUserDataSyncResourceProviderService:getLocalSyncedProfiles"
		| "IUserDataSyncResourceProviderService:getRemoteSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getLocalSyncResourceHandles"
		| "IUserDataSyncResourceProviderService:getAssociatedResources"
		| "IUserDataSyncResourceProviderService:getLocalSyncedMachines" => {
			Some(Ok(json!([])))
		},

		"IUserDataSyncResourceProviderService:getMachineId"
		| "IUserDataSyncResourceProviderService:resolveContent" => {
			Some(Ok(Value::Null))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn UserDataSync_Reports_No_Provider() {
		assert_eq!(
			Route("userDataSync:_getInitialData", &[])
				.expect("initial arm")
				.unwrap(),
			json!([0, [], null])
		);

		assert_eq!(
			Route("userDataSync:hasPreviouslySynced", &[])
				.expect("synced arm")
				.unwrap(),
			json!(false)
		);

		assert!(
			Route("userDataSync:accept", &[json!({})])
				.expect("accept arm")
				.is_ok()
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

		assert!(
			Route("userDataAutoSync:turnOn", &[])
				.expect("autosync arm")
				.is_ok()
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

		assert!(Route("userDataSync:unknown", &[]).is_none());

		assert!(Route("userDataSyncAccount:unknown", &[]).is_none());
	}
}
