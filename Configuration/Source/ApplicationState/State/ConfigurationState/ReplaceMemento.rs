//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReplaceMemento: ReplaceMemento

/// Replaces every entry in `Map` with the entries of `Storage`.
pub(crate) fn Fn(
	Map:&BBTreeMap<String, serde_json::Value>,

	Storage:HashMap<String, serde_json::Value>,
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

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
