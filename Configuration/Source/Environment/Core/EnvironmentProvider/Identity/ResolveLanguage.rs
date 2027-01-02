//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveLanguage: resolves the UI language: CLI `--locale` override, configured `locale`, `VSCODE_NLS_CONFIG` and POSIX locale variables

/// Resolves the UI language: the CLI `--locale` override wins, then an
/// explicit configured `locale`, then `VSCODE_NLS_CONFIG`
/// (`resolvedLanguage`, `userLocale`, `locale`), then `VSLANG`, `LC_ALL`,
/// `LC_MESSAGES` and `LANG` (POSIX precedence); the shared
/// `Common::Localization::ResolveLanguage` owner normalizes every candidate and
/// defaults to `en`. Environment reads go through `Hosted::Environment::Read`.
pub fn Fn(Configured: Option<&str>) -> String {
	let CLI = crate::CLI::LaunchOverrides::Get().Locale.clone();

	let Environment = Common::Localization::Language_Environment {
		VSCODE_NLS_CONFIG: Hosted::Environment::Read::String(
			"VSCODE_NLS_CONFIG",
		),

		VSLANG: Hosted::Environment::Read::String("VSLANG"),

		LC_ALL: Hosted::Environment::Read::String("LC_ALL"),

		LC_MESSAGES: Hosted::Environment::Read::String("LC_MESSAGES"),

		LANG: Hosted::Environment::Read::String("LANG"),
	};

	Common::Localization::ResolveLanguage(
		CLI.as_deref()
			.filter(|Locale| !Locale.trim().is_empty())
			.or(Configured),
		&Environment,
		None,
	)
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use Common::{
	Environment::Values::DTO::{
		LogLevel::DTOLogLevel as LogLevel,
		UIKind::DTOUIKind as UIKind,
	},
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;

use super::super::{
	super::{MountainEnvironment, SubscriptionProvider},
	NormalizeLanguage,
};
use crate::Environment::Terminal;
