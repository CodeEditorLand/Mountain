//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::Delete: removes the variable mutation for `variable` from the given extension's collection

/// Removes the variable mutation for `variable` from the given extension's
/// collection. Idempotent: calling for a non-existent variable is a no-op.
pub fn Fn(ExtensionID: &str, Variable: &str) {
	Get().update(ExtensionID, |_, Entry| {
		Entry.Mutators.remove(Variable);
	});
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::State::Get::Fn as Get;
