//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ResetRemote: `userDataSync:resetRemote`

/// `userDataSync:resetRemote`.
pub fn Fn() -> Result<serde_json::Value, String> {
	super::ClearRemote::Fn("resetRemote")
}
