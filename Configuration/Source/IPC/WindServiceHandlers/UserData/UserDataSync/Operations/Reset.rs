//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::Reset: fn

/// `userDataSync:reset`.
pub fn Fn() -> Result<serde_json::Value, String> {

	super::ClearRemote::Fn("reset")
}
