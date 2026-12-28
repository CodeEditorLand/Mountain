//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::QueueStorageWrite: queue one snapshot for the shared persistence owner

/// Queues one snapshot for `IsGlobalScope`'s configured path through the
/// shared `Hosted::Persistence::Store` owner, which coalesces the latest
/// snapshot and schedules the one debounced flush.
pub(crate) fn Fn(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Map:Arc<BBTreeMap<String, Value>>,
) {
	let PathOption = if IsGlobalScope {
		Some(env.ApplicationState.GlobalMementoPath.lock().clone())
	} else {
		env.ApplicationState.WorkSpaceMementoPath.lock().clone()
	};

	if let Some(StoragePath) = PathOption {
		let Entries:BTreeMap<String, Value> =
			Map.range_cloned::<String, _>(..).collect();

		MementoStore::Queue(&StoragePath, Entries);
	}
}

use std::{collections::BTreeMap, sync::Arc};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::Internal::Persistence::MementoStore,
	Environment::MountainEnvironment::MountainEnvironment,
};
