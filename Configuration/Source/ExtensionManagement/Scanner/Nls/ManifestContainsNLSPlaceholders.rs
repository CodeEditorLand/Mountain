//! # LibraryMountain::ExtensionManagement::Scanner::Nls::ManifestContainsNLSPlaceholders: ManifestContainsNLSPlaceholders

/// Walk a manifest value and return true as soon as any `%placeholder%` string
/// is encountered. Used to decide whether a missing `package.nls.json` bundle
/// is a real problem or a shipped-as-English extension.
pub(in crate::ExtensionManagement::Scanner) fn Fn(Value:&Value) -> bool {

	match Value {
		serde_json::Value::String(Text) => {
			Text.len() >= 2
				&& Text.starts_with('%')

				&& Text.ends_with('%')

				&& !Text[1..Text.len() - 1].contains('%')
		},

		serde_json::Value::Array(Items) => {
			Items.iter().any(super::ManifestContainsNLSPlaceholders::Fn)
		},

		serde_json::Value::Object(Object) => {
			Object.values().any(super::ManifestContainsNLSPlaceholders::Fn)
		},

		_ => false,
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
