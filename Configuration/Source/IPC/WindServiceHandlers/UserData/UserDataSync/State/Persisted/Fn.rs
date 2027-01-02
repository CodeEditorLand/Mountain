//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Persisted::Fn: writes `{ account, machines, autoSync, lastSyncTime }`

/// Writes `{ account, machines, autoSync, lastSyncTime }`.
pub fn Fn(Value: &State) -> Result<(), String> {
	let Store = super::OpenState::Fn()?;

	let Account = json!({
		"authenticationProviderId": Value.Account.AuthenticationProviderId,
		"token": Value.Account.Token,
	});

	let Machines = json!(
		Value
			.Machines
			.iter()
			.map(|Machine| {
				json!({
					"id": Machine.Id,
					"isCurrent": Machine.IsCurrent,
					"name": Machine.Name,
				})
			})
			.collect::<Vec<_>>()
	);

	let AutoSync = Value.AutoSyncEnabled;

	let LastSyncTime = Value.LastSyncTime;

	Store
		.Modify(|Entries| {
			let mut Parsed: serde_json::Map<String, Value> =
				std::mem::take(&mut *Entries).into_iter().collect();

			Parsed.insert("account".into(), Account);

			Parsed.insert("machines".into(), Machines);

			Parsed.insert("autoSync".into(), serde_json::Value::Bool(AutoSync));

			Parsed.insert(
				"lastSyncTime".into(),
				LastSyncTime
					.map(|Time| json!(Time))
					.unwrap_or(serde_json::Value::Null),
			);

			*Entries = Parsed.into_iter().collect();

			((), true)
		})
		.map_err(|Error| format!("sync state not persisted: {Error}"))?;

	Ok(())
}

use serde_json::{Value, json};

use super::State;
