//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Reset: fn

/// Clears the shared state (tests only).
pub fn Fn() {

	let mut Guard = super::Shared::Fn().lock();

	*Guard = super::State::default();
}
