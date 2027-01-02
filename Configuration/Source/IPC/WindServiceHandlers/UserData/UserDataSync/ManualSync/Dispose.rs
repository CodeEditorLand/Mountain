//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Dispose: `manualSync/dispose`

/// `manualSync/dispose`.
pub fn Fn(Id: &str) -> Result<serde_json::Value, String> {
	let mut Guard = super::super::State::Shared::Fn().lock();

	if let Some(Operation) =
		Guard.Operations.iter_mut().find(|Operation| Operation.Id == Id)
	{
		Operation.Cancelled = true;
	}

	Ok(serde_json::Value::Null)
}
