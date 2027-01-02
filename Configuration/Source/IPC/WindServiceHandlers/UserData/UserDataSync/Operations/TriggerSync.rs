//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::TriggerSync: `userDataAutoSync:triggerSync`

/// `userDataAutoSync:triggerSync`.
pub fn Fn(
	_Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	if super::super::State::UsableStore::Fn().is_none() {
		return Ok(serde_json::Value::Null);
	}

	let mut Guard = super::super::State::Shared::Fn().lock();

	if !Guard.AutoSyncEnabled || Guard.Account.Token.is_empty() {
		return Ok(serde_json::Value::Null);
	}

	Guard.LastSyncTime = Some(Hosted::Time::Now_Millis::Fn() as i64);

	let Snapshot = Guard.clone();

	super::super::State::Persisted::Fn(&Snapshot)?;

	Ok(serde_json::Value::Null)
}
