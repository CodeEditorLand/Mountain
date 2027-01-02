//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Shared: the one process-wide shared sync state, loaded from the state record

/// The one process-wide shared sync state, loaded from the state record.
static Shared: LazyLock<parking_lot::Mutex<State>> =
	LazyLock::new(|| parking_lot::Mutex::new(super::Persisted::Load::Fn()));

/// Accesses the one shared sync state.
pub fn Fn() -> &'static LazyLock<parking_lot::Mutex<State>> { &Shared }

use std::sync::LazyLock;

use super::State;
