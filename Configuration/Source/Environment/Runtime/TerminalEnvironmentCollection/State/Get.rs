//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::State::Get: leaf

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::Registry::Const as Registry;
/// Returns the initialised process-wide registry.
pub(in crate::Environment::Runtime::TerminalEnvironmentCollection) fn Fn() -> &'static BBTreeMap<String, ExtensionCollection> {
	Registry.get_or_init(BBTreeMap::new)
}
