//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Merge: `manualSync/merge`

/// `manualSync/merge`.
pub fn Fn(Id: &str) -> Result<serde_json::Value, String> {
	let mut Guard = super::super::State::Shared::Fn().lock();

	let Operation = Guard
		.Operations
		.iter_mut()
		.find(|Operation| Operation.Id == Id)
		.ok_or_else(|| format!("Manual sync task not found: {Id}"))?;

	if Operation.Cancelled {
		return Err(format!("Manual sync task {Id} was cancelled"));
	}

	Ok(serde_json::Value::Null)
}
