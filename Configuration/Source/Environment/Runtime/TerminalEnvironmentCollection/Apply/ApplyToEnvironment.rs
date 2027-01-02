//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Apply::ApplyToEnvironment: apply every registered mutation across every extension to the supplied env map

/// Apply every registered mutation across every extension to the supplied
/// env map. Mutations are deterministic per (extensionID, variable);
/// across extensions the order is iteration-stable but unordered, so
/// avoid relying on cross-extension ordering for the same variable
/// (matches VS Code's documented behavior).
pub fn Fn(Environment: &mut BBTreeMap<String, String>) {
	let Snapshot: Vec<(String, ExtensionCollection)> =
		Get().range_cloned::<String, _>(..).collect();

	for (_ExtID, Collection) in Snapshot {
		for Mut in Collection.Mutators.values() {
			let Inherited =
				M!(Environment.get(&Mut.Variable).cloned() |> Default);

			let Next = match Mut.Kind {
				MutatorType::Replace => Mut.Value.clone(),

				MutatorType::Append => format!("{}{}", Inherited, Mut.Value),

				MutatorType::Prepend => format!("{}{}", Mut.Value, Inherited),
			};

			Environment.insert(Mut.Variable.clone(), Next);
		}
	}
}

use std::sync::OnceLock;

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use super::super::{
	Mutations::{
		Append::Fn as Append,
		Prepend::Fn as Prepend,
		Replace::Fn as Replace,
	},
	State::Get::Fn as Get,
	Types::{
		ExtensionCollection::TypesExtensionCollection as ExtensionCollection,
		MutatorType::TypesMutatorType as MutatorType,
	},
};
