//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Apply::Serialize: serializes every non-empty extension collection

/// Serializes every non-empty extension collection into the
/// `[extensionId, [[variable, { type, value, variable }], ...]]` shape
/// `$initEnvironmentVariableCollections` carries.
///
/// `type` is the `EnvironmentVariableMutatorType` numeric value (`Replace` 1,
/// `Append` 2, `Prepend` 3). Empty collections are omitted so the extension
/// host is not seeded with no-op entries.
pub fn Fn() -> Value {
	let Snapshot: Vec<(String, ExtensionCollection)> =
		Get().range_cloned::<String, _>(..).collect();

	Value::Array({
		let Eliminated: Vec<Value> = Snapshot
			.into_iter()
			.filter_map(|(ExtensionID, Collection)| {
				if Collection.Mutators.is_empty() {
					return None;
				}

				let Mutators: Vec<Value> = Collection
					.Mutators
					.values()
					.map(|Mut| {
						json!([
							Mut.Variable.clone(),

							{
								"type": Mut.Kind as u8,
								"value": Mut.Value.clone(),
								"variable": Mut.Variable.clone(),
							},
						])
					})
					.collect();

				Some(json!([ExtensionID, Mutators]))
			})
			.collect();

		Eliminated
	})
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::{
	State::Get::Fn as Get,
	Types::ExtensionCollection::TypesExtensionCollection as ExtensionCollection,
};
