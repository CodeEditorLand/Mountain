//! # LibraryMountain::ExtensionManagement::Scanner::NLS::Preferred_Locales: Preferred_Locales

/// The display locales to try for `package.nls.<locale>.json`, most specific
/// first: the CLI `--locale` override, then `VSCODE_NLS_CONFIG.locale`, then
/// `VSLANG`, `LC_ALL`, `LC_MESSAGES` and `LANG`. English is skipped because
/// `package.nls.json` is the English default.
pub(in crate::ExtensionManagement::Scanner) fn Fn() -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Push = |Raw:&str| {
		let Normalized = Raw
			.trim()
			.trim_end_matches(".UTF-8")
			.trim_end_matches(".utf-8")
			.to_lowercase()
			.replace('_', "-");

		let Locale = Normalized.split('.').next().unwrap_or("").to_string();

		if Locale.is_empty()
			|| Locale == "c"
			|| Locale == "posix"
			|| Locale == "en"
			|| Locale.starts_with("en-")
		{
			return;
		}

		if !Out.contains(&Locale) {
			Out.push(Locale.clone());
		}

		if let Some((Language, _)) = Locale.split_once('-') {
			let Language = Language.to_string();

			if !Language.is_empty() && !Out.contains(&Language) {
				Out.push(Language);
			}
		}
	};

	if let Some(Locale) = crate::CLI::LaunchOverrides::Get().Locale.as_deref() {
		Push(Locale);
	}

	if let Ok(Config) = std::env::var("VSCODE_NLS_CONFIG") {
		if let Ok(Parsed) = serde_json::from_str::<Value>(&Config) {
			if let Some(Locale) = Parsed.get("locale").and_then(Value::as_str) {
				Push(Locale);
			}
		}
	}

	for Key in ["VSLANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
		if let Ok(Raw) = std::env::var(Key) {
			Push(&Raw);
		}
	}

	drop(Push);

	Out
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
