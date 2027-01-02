//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ResetLocal: `userDataSync:resetLocal`

/// `userDataSync:resetLocal`.
pub fn Fn() -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("resetLocal")?;

	super::super::LocalData::Clear::Fn()?;

	super::super::State::Fired::Fn("onDidResetLocal");

	Ok(serde_json::Value::Null)
}
