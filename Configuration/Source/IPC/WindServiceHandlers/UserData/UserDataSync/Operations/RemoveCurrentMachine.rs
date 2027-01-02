//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::RemoveCurrentMachine: `userDataSyncMachines:removeCurrentMachine`

/// `userDataSyncMachines:removeCurrentMachine`.
pub fn Fn() -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("removeCurrentMachine")?;

	let mut Guard = super::super::State::Shared::Fn().lock();

	Guard.Machines.retain(|Machine| !Machine.IsCurrent);

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
