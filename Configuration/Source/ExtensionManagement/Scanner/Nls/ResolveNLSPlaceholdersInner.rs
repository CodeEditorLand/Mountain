//! # LibraryMountain::ExtensionManagement::Scanner::Nls::ResolveNLSPlaceholdersInner: ResolveNLSPlaceholdersInner

/// Internal NLS walker that also counts substitutions made vs. unresolved
/// placeholders it saw, so the outer scanner can log a one-line summary per
/// extension.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	Value:&mut Value,

	NLS:&Map<String, Value>,

	Replaced:&mut u32,

	Unresolved:&mut u32,
) {

	match Value {
		serde_json::Value::String(Text) => {
			if Text.len() >= 2 && Text.starts_with('%') && Text.ends_with('%') {
				let Key = &Text[1..Text.len() - 1];

				if !Key.is_empty() && !Key.contains('%') {
					match NLS.get(Key).and_then(|v| v.as_str()) {
						Some(Replacement) => {
							*Text = Replacement.to_string();
							*Replaced += 1;
						},

						None => {
							*Unresolved += 1;
						},
					}
				}
			}
		},

		serde_json::Value::Array(Items) => {
			for Item in Items {
				super::ResolveNLSPlaceholdersInner::Fn(
					Item, NLS, Replaced, Unresolved,
				);
			}
		},

		serde_json::Value::Object(Map) => {
			for (_, FieldValue) in Map {
				super::ResolveNLSPlaceholdersInner::Fn(
					FieldValue, NLS, Replaced, Unresolved,
				);
			}
		},

		_ => {},
	}
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};

use futures::future::join_all;

use serde_json::{Map, Value};

use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
