//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::HasPreviouslySynced: `userDataSync:hasPreviouslySynced`

/// `userDataSync:hasPreviouslySynced`.
pub fn Fn() -> bool {
	let Guard = super::super::State::Shared::Fn().lock();

	Guard.LastSyncTime.is_some()
}
