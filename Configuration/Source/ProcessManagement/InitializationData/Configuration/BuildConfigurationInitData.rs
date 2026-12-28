//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData: configuration init payload
//!
//! ## Contract
//!
//! - `Fn(<Merged>, <User>, <Workspace>, <Folders>) -> Value`: builds the
//!   vanilla `IConfigurationInitData` payload from raw settings maps, using
//!   `Runtime::ModelOf::Fn` for each vanilla `ConfigurationModel`.
//! - Emits the six vanilla scopes (`defaults`, `policy`, `application`,
//!   `userLocal`, `userRemote`, `workspace`), `folders` pairs and
//!   `configurationScopes`.
//!
//! ## Limits
//!
//! - Only `defaults`, `userLocal`, `workspace` and `folders` carry settings;
//!   the other scopes are empty models.

/// Builds the vanilla `IConfigurationInitData` payload from raw settings maps.
pub(crate) fn Fn(
	Merged:&Value,

	User:&Value,

	Workspace:&Value,

	Folders:&[(Value, Value)],
) -> Value {

	let Empty = || json!({ "contents": {}, "keys": [], "overrides": [] });

	let FoldersWire:Vec<Value> = Folders
		.iter()
		.map(|(URI, Settings)| {
			json!([
				URI,

				crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(
					Settings
				)
			])
		})
		.collect();

	json!({
		"application": Empty(),
		"configurationScopes": [],
		"defaults": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(Merged),
		"folders": FoldersWire,
		"policy": Empty(),
		"userLocal": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(User),
		"userRemote": Empty(),
		"workspace": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(Workspace),
	})
}

use serde_json::{Value, json};
