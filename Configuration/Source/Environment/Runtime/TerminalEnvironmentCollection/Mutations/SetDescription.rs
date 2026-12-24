//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::SetDescription: leaf

/// Sets a user-facing description for the given extension's collection.
pub fn Fn(ExtensionID:&str, Description:Option<String>) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Description = Description;
		},
	);
}

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::super::State::Get::Fn as Get;
