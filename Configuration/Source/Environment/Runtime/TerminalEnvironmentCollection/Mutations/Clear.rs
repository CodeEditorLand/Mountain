//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::Clear: leaf

/// Removes all variable mutations for the given extension.
pub fn Fn(ExtensionID:&str) {

	Get().update(ExtensionID, |_, Entry| {
		Entry.Mutators.clear();
	});
}

use std::{collections::HashMap, sync::OnceLock};

use bbtree::BBTreeMap;

use serde_json::{Value, json};

use super::super::State::Get::Fn as Get;
