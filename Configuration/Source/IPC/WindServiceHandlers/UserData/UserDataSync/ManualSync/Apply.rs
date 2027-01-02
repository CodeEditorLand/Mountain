//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Apply: `manualSync/apply`

/// `manualSync/apply`.
pub fn Fn(Id: &str) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("manualSync/apply")?;

	let mut Guard = super::super::State::Shared::Fn().lock();

	let Position = Guard
		.Operations
		.iter()
		.position(|Operation| Operation.Id == Id)
		.ok_or_else(|| format!("Manual sync task not found: {Id}"))?;

	if Guard.Operations[Position].Cancelled {
		return Err(format!("Manual sync task {Id} was cancelled"));
	}

	Guard.Operations.remove(Position);

	Guard.LastSyncTime = Some(Hosted::Time::Now_Millis::Fn() as i64);

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
