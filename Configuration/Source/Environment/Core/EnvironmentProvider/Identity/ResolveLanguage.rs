//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveLanguage: fn

/// Resolves the UI language: the CLI `--locale` override wins, then an
/// explicit configured `locale`, then `VSCODE_NLS_CONFIG`
/// (`resolvedLanguage`, `userLocale`, `locale`), then `VSLANG`, `LC_ALL`,
/// `LC_MESSAGES` and `LANG` (POSIX precedence); the shared
/// `Common::Localization::ResolveLanguage` owner normalizes every candidate and
/// defaults to `en`. Environment reads go through `Hosted::Environment::Read`.
pub fn Fn(Configured:Option<&str>) -> String {

	let Cli = crate::CLI::LaunchOverrides::Get().Locale.clone();

	let Chosen = Cli
		.as_deref()
		.filter(|Locale| !Locale.trim().is_empty())
		.or(Configured);

	let Environment = Common::Localization::Language_Environment {
		VSCODE_NLS_CONFIG:Hosted::Environment::Read::String(
			"VSCODE_NLS_CONFIG",
		),

		VSLANG:Hosted::Environment::Read::String("VSLANG"),

		LC_ALL:Hosted::Environment::Read::String("LC_ALL"),

		LC_MESSAGES:Hosted::Environment::Read::String("LC_MESSAGES"),

		LANG:Hosted::Environment::Read::String("LANG"),
	};

	Common::Localization::ResolveLanguage(Chosen, &Environment, None)
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use Common::{
	Environment::Values::DTO::{
		LogLevel::Enum as LogLevel,
		UIKind::Enum as UIKind,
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
