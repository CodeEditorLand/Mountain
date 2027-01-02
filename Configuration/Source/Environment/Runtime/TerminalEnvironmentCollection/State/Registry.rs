//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::State::Registry: process-wide registry of per-extension mutation collections

/// Process-wide registry of per-extension mutation collections.
pub(crate) static Const: OnceLock<BBTreeMap<String, ExtensionCollection>> =
	OnceLock::new();

use std::sync::OnceLock;

use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::TypesExtensionCollection as ExtensionCollection;
