//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Shared: fn

/// The one process-wide shared sync state, loaded from the state record.
static Shared: LazyLock<parking_lot::Mutex<State>> =
	LazyLock::new(|| parking_lot::Mutex::new(super::Persisted::Load::Fn()));

/// Accesses the one shared sync state.
pub fn Fn() -> &'static LazyLock<parking_lot::Mutex<State>> {

	&Shared
}

use super::State;

use std::sync::LazyLock;
