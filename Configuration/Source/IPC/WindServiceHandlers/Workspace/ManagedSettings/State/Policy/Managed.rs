//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Managed: managed bag
//!
//! ## Contract
//!
//! - `Fn() -> Value`: reads every watched definition's value from the OS-native
//!   policy store and returns the present values as a JSON object.
//!
//! ## Limits
//!
//! - Only keys in `Definitions::Fn()` are read; values that fail to parse as
//!   the declared kind are omitted.

/// Read every watched definition's value from the OS-native policy store.
pub fn Fn() -> Value {
	let Snapshot: Vec<(String, Kind::PolicyKindEnum)> = Definitions::Fn()
		.lock()
		.iter()
		.map(|(Key, Kind)| (Key.clone(), *Kind))
		.collect();

	let mut Out = Map::new();

	for (Key, Kind) in Snapshot {
		if let Some(Value) = NativeValue::Fn(&Key, Kind) {
			Out.insert(Key, Value);
		}
	}

	Value::Object(Out)
}

use serde_json::{Map, Value};

use super::{Definitions, Kind, NativeValue};
