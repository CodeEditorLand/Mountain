//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::HasPreviouslySynced: fn

/// `userDataSync:hasPreviouslySynced`.
pub fn Fn() -> bool {

	let Guard = super::super::State::Shared::Fn().lock();

	Guard.LastSyncTime.is_some()
}
