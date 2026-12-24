//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData: configuration init payload
//!
//! ## Contract
//!
//! - `Fn(<Merged>, <User>, <Workspace>, <Folders>) -> Value`: builds the
//!   vanilla `IConfigurationInitData` payload from raw settings maps.
//! - Emits the six vanilla scopes (`defaults`, `policy`, `application`,
//!   `userLocal`, `userRemote`, `workspace`), `folders` pairs and
//!   `configurationScopes`.
//!
//! ## Limits
//!
//! - Only `defaults`, `userLocal`, `workspace` and `folders` carry settings;
//!   the other scopes are empty models.

use serde_json::{Value, json};

/// Builds the vanilla `IConfigurationInitData` payload from raw settings maps.
pub(in super::super) fn Fn(
	Merged:&Value,

	User:&Value,

	Workspace:&Value,

	Folders:&[(Value, Value)],
) -> Value {
	let Empty = || json!({ "contents": {}, "keys": [], "overrides": [] });

	let FoldersWire:Vec<Value> = Folders
		.iter()
		.map(|(URI, Settings)| {
			json!([URI, super::ConfigurationModelOf::Fn(Settings)])
		})
		.collect();

	json!({
		"application": Empty(),
		"configurationScopes": [],
		"defaults": super::ConfigurationModelOf::Fn(Merged),
		"folders": FoldersWire,
		"policy": Empty(),
		"userLocal": super::ConfigurationModelOf::Fn(User),
		"userRemote": Empty(),
		"workspace": super::ConfigurationModelOf::Fn(Workspace),
	})
}
