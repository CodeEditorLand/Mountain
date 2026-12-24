//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::State::Get: leaf

/// Returns the initialised process-wide registry.
pub(crate) fn Fn() -> &'static BBTreeMap<String, ExtensionCollection> {
	Registry.get_or_init(BBTreeMap::new)
}

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::Registry::Const as Registry;
