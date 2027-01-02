//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::CleanUpRemoteData: `userDataSync:cleanUpRemoteData`

/// `userDataSync:cleanUpRemoteData`.
pub fn Fn() -> Result<serde_json::Value, String> {
	super::ClearRemote::Fn("cleanUpRemoteData")
}
