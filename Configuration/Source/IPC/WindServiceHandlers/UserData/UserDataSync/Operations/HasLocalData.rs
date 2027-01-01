//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::HasLocalData: fn

/// `userDataSync:hasLocalData`.
pub fn Fn() -> bool {

	!super::super::LocalData::Load::Fn().is_empty()
}
