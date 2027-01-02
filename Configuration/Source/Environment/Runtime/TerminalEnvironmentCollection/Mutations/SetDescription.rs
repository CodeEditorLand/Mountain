//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::SetDescription: sets a user-facing description for the given extension's collection

/// Sets a user-facing description for the given extension's collection.
pub fn Fn(ExtensionID: &str, Description: Option<String>) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Description = Description;
		},
	);
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::{
	State::Get::Fn as Get,
	Types::ExtensionCollection::TypesExtensionCollection as ExtensionCollection,
};
