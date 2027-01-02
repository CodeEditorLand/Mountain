//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Reset: clears the shared state (tests only)

/// Clears the shared state (tests only).
pub fn Fn() {
	let mut Guard = super::Shared::Fn().lock();

	*Guard = super::State::default();
}
