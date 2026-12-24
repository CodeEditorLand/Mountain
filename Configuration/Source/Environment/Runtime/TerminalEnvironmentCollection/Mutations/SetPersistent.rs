//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Mutations::SetPersistent: leaf

/// Sets whether the given extension's mutations survive a window reload.
pub fn Fn(ExtensionID:&str, Persistent:bool) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Persistent = Persistent;
		},
	);
}

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Types::ExtensionCollection::Struct as ExtensionCollection;
use super::super::State::Get::Fn as Get;
