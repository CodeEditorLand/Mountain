//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Stop: `manualSync/stop`

/// `manualSync/stop`.
pub fn Fn(Id: &str) -> Result<serde_json::Value, String> {
	let mut Guard = super::super::State::Shared::Fn().lock();

	let Position = Guard
		.Operations
		.iter()
		.position(|Operation| Operation.Id == Id)
		.ok_or_else(|| format!("Manual sync task not found: {Id}"))?;

	Guard.Operations.remove(Position);

	Ok(serde_json::Value::Null)
}
