//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::Prepend: prepends `value` before the inherited value of `variable` for the given extension

/// Prepends `value` before the inherited value of `variable` for the given
/// extension.
pub fn Fn(ExtensionID: &str, Variable: String, Value: String) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Kind: MutatorType::Prepend, Value, Variable },
			);
		},
	);
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::{
	State::Get::Fn as Get,
	Types::{
		ExtensionCollection::TypesExtensionCollection as ExtensionCollection,
		Mutator::TypesMutator as Mutator,
		MutatorType::TypesMutatorType as MutatorType,
	},
};
use self::Fn as Prepend;
