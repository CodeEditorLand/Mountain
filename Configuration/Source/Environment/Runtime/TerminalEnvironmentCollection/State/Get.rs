//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::State::Get: returns the initialised process-wide registry

/// Returns the initialised process-wide registry.
pub(crate) fn Fn() -> &'static BBTreeMap<String, ExtensionCollection> {
	Registry.get_or_init(BBTreeMap::new)
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::{
	super::Types::ExtensionCollection::TypesExtensionCollection as ExtensionCollection,
	Registry::Const as Registry,
};
