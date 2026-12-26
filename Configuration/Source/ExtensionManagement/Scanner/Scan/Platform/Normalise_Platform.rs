//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Normalise_Platform: Normalise_Platform

/// Normalises one target-platform string to VS Code's lowercase spelling;
/// `universal`, `undefined`, `unknown` and unsafe values are treated as
/// universal (`None`).
pub(in crate::ExtensionManagement::Scanner) fn Fn(Raw:&str) -> Option<String> {

	let Text = Raw.trim().to_lowercase();

	if Text.is_empty()

		|| matches!(Text.as_str(), "universal" | "undefined" | "unknown")

	{
		return None;
	}

	if Text.len() > 64
		|| !Text.chars().all(|Character| {
			Character.is_ascii_alphanumeric()

				|| matches!(Character, '-' | '_' | '.')
		}) {
		return None;
	}

	Some(Text)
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
