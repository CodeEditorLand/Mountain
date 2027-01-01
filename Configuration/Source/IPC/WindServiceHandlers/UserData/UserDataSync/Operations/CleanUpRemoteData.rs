//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::CleanUpRemoteData: fn

/// `userDataSync:cleanUpRemoteData`.
pub fn Fn() -> Result<serde_json::Value, String> {

	super::ClearRemote::Fn("cleanUpRemoteData")
}
