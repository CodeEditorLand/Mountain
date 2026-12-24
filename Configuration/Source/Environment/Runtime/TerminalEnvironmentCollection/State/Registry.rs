//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::State::Registry: leaf

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
/// Process-wide registry of per-extension mutation collections.
pub(in crate::Environment::Runtime::TerminalEnvironmentCollection) static Const:OnceLock<BBTreeMap<String, ExtensionCollection>> =
	OnceLock::new();
