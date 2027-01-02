//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::AutoSyncTurnOn: `userDataAutoSync:turnOn`

/// `userDataAutoSync:turnOn`.
pub fn Fn() -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("turnOn")?;

	let mut Guard = super::super::State::Shared::Fn().lock();

	Guard.AutoSyncEnabled = true;

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
