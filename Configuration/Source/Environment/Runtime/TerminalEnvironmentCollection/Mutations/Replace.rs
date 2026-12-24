//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::Replace: leaf

/// Replaces the value of a variable for the given extension, discarding any
/// inherited value.
pub fn Fn(ExtensionID:&str, Variable:String, Value:String) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Kind:MutatorType::Replace, Value, Variable },
			);
		},
	);
}

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::MutatorType::Enum as MutatorType;
use super::super::Types::Mutator::Struct as Mutator;
use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::super::State::Get::Fn as Get;
use self::Fn as Replace;
