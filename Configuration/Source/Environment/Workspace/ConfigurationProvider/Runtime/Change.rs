//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Change: typed configuration change payload

/// One typed configuration change (`IConfigurationChange` wire shape:
/// `{ keys, overrides }`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Change {
	/// Changed dotted keys.
	pub Keys: Vec<String>,

	/// Override entries as `[identifier, [keys]]` pairs.
	pub Overrides: Value,
}

impl Change {
	/// Builds the change for one key written to the base layer or to the
	/// `[<language>]` block.
	pub(crate) fn ForLanguage(Key: &str, Language: Option<&str>) -> Change {
		let Overrides =
			match Language.filter(|Identifier| !Identifier.is_empty()) {
				Some(Identifier) => json!([[Identifier, [Key]]]),

				None => json!([]),
			};

		Change { Keys: vec![Key.to_string()], Overrides }
	}

	/// Builds a base-only change from changed keys.
	pub(crate) fn FromKeys(Keys: Vec<String>) -> Change {
		Change { Keys, Overrides: json!([]) }
	}

	/// Returns the vanilla `{ keys, overrides }` payload.
	pub(crate) fn Payload(&self) -> Value {
		json!({ "keys": self.Keys, "overrides": self.Overrides })
	}

	/// Returns the first changed key, when the change is not empty.
	pub(crate) fn FirstKey(&self) -> Option<&str> {
		self.Keys.first().map(String::as_str)
	}

	/// Returns `true` when no key changed.
	pub(crate) fn IsEmpty(&self) -> bool { self.Keys.is_empty() }
}

use serde_json::{Value, json};
