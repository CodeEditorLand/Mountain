//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReplaceMemento: ReplaceMemento

/// Replaces every entry in `Map` with the entries of `Storage`.
pub(crate) fn Fn(
	Map: &bbtree::BBTreeMap<String, serde_json::Value>,

	Storage: BBTreeMap<String, serde_json::Value>,
) {
	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		Map.remove(&Key);
	}

	for (Key, Value) in Storage {
		let _ = Map.insert(Key, Value);
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	dev_log,
};
