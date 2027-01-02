//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Persisted::Load: loads `{ account, machines, autoSync, lastSyncTime }`

/// Loads `{ account, machines, autoSync, lastSyncTime }`.
pub fn Fn() -> State {
	let mut Loaded = State::default();

	Loaded.Store = super::ActiveStore::Fn().unwrap_or_default();

	let Store = match super::OpenState::Fn() {
		Ok(Store) => Store,

		Err(_) => {
			return Loaded;
		},
	};

	let Record = match Store.Load() {
		Ok(Loaded) => Loaded,

		Err(_) => {
			return Loaded;
		},
	};

	if let Some(Account) = Record.Record.Entries.get("account") {
		if let Some(Provider) =
			Account.get("authenticationProviderId").and_then(Value::as_str)
		{
			Loaded.Account.AuthenticationProviderId = Provider.to_string();
		}

		if let Some(Token) = Account.get("token").and_then(Value::as_str) {
			Loaded.Account.Token = Token.to_string();
		}
	}

	if let Some(Machines) =
		Record.Record.Entries.get("machines").and_then(Value::as_array)
	{
		for Entry in Machines {
			let mut Machine = super::Machine::default();

			if let Some(Id) = Entry.get("id").and_then(Value::as_str) {
				Machine.Id = Id.to_string();
			}

			if let Some(Name) = Entry.get("name").and_then(Value::as_str) {
				Machine.Name = Name.to_string();
			}

			Machine.IsCurrent = Entry
				.get("isCurrent")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			Loaded.Machines.push(Machine);
		}
	}

	Loaded.AutoSyncEnabled = Record
		.Record
		.Entries
		.get("autoSync")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	Loaded.LastSyncTime =
		Record.Record.Entries.get("lastSyncTime").and_then(Value::as_i64);

	Loaded
}

use serde_json::Value;

use super::{Machine, State};
