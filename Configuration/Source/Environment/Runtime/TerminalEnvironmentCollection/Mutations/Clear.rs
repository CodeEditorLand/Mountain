//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::Clear: removes all variable mutations for the given extension

/// Removes all variable mutations for the given extension.
pub fn Fn(ExtensionID: &str) {
	Get().update(ExtensionID, |_, Entry| {
		Entry.Mutators.clear();
	});
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::State::Get::Fn as Get;
