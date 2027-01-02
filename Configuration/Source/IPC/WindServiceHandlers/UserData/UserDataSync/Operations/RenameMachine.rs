//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::RenameMachine: `userDataSyncMachines:renameMachine`

/// `userDataSyncMachines:renameMachine`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("renameMachine")?;

	let Id = Arguments.first().and_then(serde_json::Value::as_str).ok_or_else(
		|| String::from("renameMachine expects the machine id at index 0"),
	)?;

	let Name =
		Arguments.get(1).and_then(serde_json::Value::as_str).ok_or_else(
			|| String::from("renameMachine expects the name at index 1"),
		)?;

	if Name.trim().is_empty() {
		return Err(String::from(
			"renameMachine requires a non-empty machine name",
		));
	}

	let mut Guard = super::super::State::Shared::Fn().lock();

	let Machine = Guard
		.Machines
		.iter_mut()
		.find(|Machine| Machine.Id == Id)
		.ok_or_else(|| format!("renameMachine finds no machine {Id}"))?;

	Machine.Name = Name.to_string();

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
