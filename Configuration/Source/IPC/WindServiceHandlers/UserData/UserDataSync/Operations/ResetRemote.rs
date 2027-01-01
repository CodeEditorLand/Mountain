//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ResetRemote: fn

/// `userDataSync:resetRemote`.
pub fn Fn() -> Result<serde_json::Value, String> {

	super::ClearRemote::Fn("resetRemote")
}
