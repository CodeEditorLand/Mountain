//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Persisted::Fn: fn

/// Writes `{ account, machines, autoSync, lastSyncTime }`.
pub fn Fn(Value:&State) -> Result<(), String> {
	let Store = super::OpenState::Fn()?;

	let Account = json!({
		"authenticationProviderId": Value.Account.AuthenticationProviderId,
		"token": Value.Account.Token,
	});

	let Machines = json!(Value.Machines.iter().map(|Machine| json!({
		"id": Machine.Id,
		"name": Machine.Name,
		"isCurrent": Machine.IsCurrent,
	})).collect::<Vec<_>>());

	let AutoSync = Value.AutoSyncEnabled;

	let LastSyncTime = Value.LastSyncTime;

	Store
		.Modify(|Entries| {
			Entries.insert("account".into(), Account);

			Entries.insert("machines".into(), Machines);

			Entries.insert("autoSync".into(), serde_json::Value::Bool(AutoSync));

			Entries.insert(
				"lastSyncTime".into(),
				LastSyncTime
					.map(|Time| json!(Time))
					.unwrap_or(serde_json::Value::Null),
			);

			((), true)
		})
		.map_err(|Error| format!("sync state not persisted: {Error}"))
}

use super::State;
use serde_json::json;
