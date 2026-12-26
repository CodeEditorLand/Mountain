//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync: user data sync channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   user data sync family with the no-provider state:
//!   - `userDataSync:_getInitialData` → `[0, [], null]`; `resolveContent` ack
//!     `UserDataSync:ResolveContent`; `hasPreviouslySynced`/`hasLocalData` →
//!     `false`; `accept`/`replace`/`reset`/`stop`/`pull`/`turnOn`/`turnOff` ack
//!     `UserDataSync:<Method>`;
//!   - `userDataSyncAccount:_getInitialData` ack
//!     `UserDataSyncAccount:GetInitialData`; `getAccount` ack
//!     `UserDataSyncAccount:GetAccount`;
//!   - `userDataSyncStoreManagement:_getInitialData` ack
//!     `UserDataSyncStoreManagement:GetInitialData`;
//!   - `userDataAutoSync:triggerSync`/`turnOn`/`turnOff` ack
//!     `UserDataAutoSync:<Method>`;
//!   - `userDataSyncMachines:getMachines` → `[]`; `addCurrentMachine`/
//!     `removeCurrentMachine`/`renameMachine`/`setEnablements` ack
//!     `UserDataSyncMachines:<Method>`;
//!   - `IUserDataSyncResourceProviderService` list getters → `[]`,
//!     `getMachineId` ack `IUserDataSyncResourceProviderService:GetMachineID`;
//!     `resolveContent` ack
//!     `IUserDataSyncResourceProviderService:ResolveContent`;
//!   - unknown commands under these prefixes return `None`.
//! - `MUST` report the no-account/no-provider state rather than inventing sync
//!   data or accounts.
//!
//! ## Limits
//!
//! - Does not contact any sync store, sign in an account or persist machines.
//! - Arguments are ignored.

/// Dispatches one user-data-sync-family command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"userDataSync:_getInitialData" => Some(Ok(json!([0, [], null]))),

		"userDataSync:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:ResolveContent",
				),
			))
		},

		"userDataSync:hasPreviouslySynced" | "userDataSync:hasLocalData" => {
			Some(Ok(json!(false)))
		},

		"userDataSync:accept" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:Accept",
				),
			))
		},

		"userDataSync:replace" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:Replace",
				),
			))
		},

		"userDataSync:reset" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:Reset",
				),
			))
		},

		"userDataSync:stop" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:Stop",
				),
			))
		},

		"userDataSync:pull" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:Pull",
				),
			))
		},

		"userDataSync:turnOn" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:TurnOn",
				),
			))
		},

		"userDataSync:turnOff" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSync:TurnOff",
				),
			))
		},

		"userDataSyncAccount:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncAccount:GetInitialData",
				),
			))
		},

		"userDataSyncAccount:getAccount" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncAccount:GetAccount",
				),
			))
		},

		"userDataSyncStoreManagement:_getInitialData" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncStoreManagement:GetInitialData",
				),
			))
		},

		"userDataAutoSync:triggerSync" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataAutoSync:TriggerSync",
				),
			))
		},

		"userDataAutoSync:turnOn" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataAutoSync:TurnOn",
				),
			))
		},

		"userDataAutoSync:turnOff" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataAutoSync:TurnOff",
				),
			))
		},

		"userDataSyncMachines:getMachines" => Some(Ok(json!([]))),

		"userDataSyncMachines:addCurrentMachine" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncMachines:AddCurrentMachine",
				),
			))
		},

		"userDataSyncMachines:removeCurrentMachine" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncMachines:RemoveCurrentMachine",
				),
			))
		},

		"userDataSyncMachines:renameMachine" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncMachines:RenameMachine",
				),
			))
		},

		"userDataSyncMachines:setEnablements" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"UserDataSyncMachines:SetEnablements",
				),
			))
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
				Store::Foundation::Discard::Reason::Struct::New(
					"IUserDataSyncResourceProviderService:GetMachineId",
				),
			))
		},

		"IUserDataSyncResourceProviderService:resolveContent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"IUserDataSyncResourceProviderService:ResolveContent",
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

		assert_eq!(
			Route("IUserDataSyncResourceProviderService:resolveContent", &[])
				.expect("provider resolve arm")
				.unwrap(),

			Value::Null
		);

		assert!(Route("userDataSync:unknown", &[]).is_none());

		assert!(Route("userDataSyncAccount:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
