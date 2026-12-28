//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveLanguage: fn

/// Resolves the UI language: the CLI `--locale` override wins, then an
/// explicit configured `locale`, then `VSCODE_NLS_CONFIG`
/// (`resolvedLanguage`, `userLocale`, `locale`), then `VSLANG`, `LC_ALL`,
/// `LC_MESSAGES` and `LANG` (POSIX precedence); every candidate is normalized
/// through `NormalizeLanguage`, and the fallback is `en`.
pub fn Fn(Configured:Option<&str>) -> String {
	if let Some(Locale) = crate::CLI::LaunchOverrides::Get().Locale.as_deref() {
		if !Locale.trim().is_empty() {
			return NormalizeLanguage::Fn(Locale);
		}
	}

	if let Some(Locale) = Configured {
		if !Locale.trim().is_empty() {
			return NormalizeLanguage::Fn(Locale);
		}
	}

	if let Ok(Config) = std::env::var("VSCODE_NLS_CONFIG") {
		if let Ok(Parsed) = serde_json::from_str::<Value>(&Config) {
			for Key in ["resolvedLanguage", "userLocale", "locale"] {
				if let Some(Locale) = Parsed.get(Key).and_then(Value::as_str) {
					if !Locale.trim().is_empty() {
						return NormalizeLanguage::Fn(Locale);
					}
				}
			}
		}
	}

	for Key in ["VSLANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
		if let Ok(Raw) = std::env::var(Key) {
			if !Raw.trim().is_empty() {
				return NormalizeLanguage::Fn(&Raw);
			}
		}
	}

	"en".to_string()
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
