//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Apply::ApplyToEnvironment: leaf

/// Apply every registered mutation across every extension to the supplied
/// env map. Mutations are deterministic per (extensionID, variable);
/// across extensions the order is iteration-stable but unordered, so
/// avoid relying on cross-extension ordering for the same variable
/// (matches VS Code's documented behavior).
pub fn Fn(Environment:&mut HashMap<String, String>) {
	let Snapshot:Vec<(String, ExtensionCollection)> =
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

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::MutatorType::Enum as MutatorType;
use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::super::State::Get::Fn as Get;
use super::super::Mutations::Replace::Fn as Replace;
use super::super::Mutations::Append::Fn as Append;
use super::super::Mutations::Prepend::Fn as Prepend;
