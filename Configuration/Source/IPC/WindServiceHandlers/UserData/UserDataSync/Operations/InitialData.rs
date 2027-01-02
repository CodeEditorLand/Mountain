//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::InitialData: `userDataSync:_getInitialData`

/// `userDataSync:_getInitialData`.
pub fn Fn() -> serde_json::Value {
	let Guard = super::super::State::Shared::Fn().lock();

	let Status = match super::super::State::UsableStore::Fn() {
		Some(_) => "idle",

		None => "uninitialized",
	};

	json!([Status, [], Guard.LastSyncTime])
}

use serde_json::json;
