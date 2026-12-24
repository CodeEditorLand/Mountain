//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::NormalizeLanguage: fn

/// Normalizes one locale identifier to the VS Code language-pack spelling used
/// by `ExtHostInitData.environment.appLanguage`: strips the POSIX encoding and
/// modifier (`de_DE.UTF-8@euro` -> `de`), lowercases, maps `_` to `-`,
/// treats `C`/`POSIX`/empty as `en`, collapses English variants to `en`, maps
/// Chinese variants to `zh-cn`/`zh-tw`, keeps `pt-br`, and otherwise keeps
/// only the language subtag (`de-de` -> `de`).
pub fn Fn(Raw:&str) -> String {
	let Trimmed = Raw.trim();

	let WithoutEncoding = Trimmed.split('.').next().unwrap_or(Trimmed);

	let WithoutModifier =
		WithoutEncoding.split('@').next().unwrap_or(WithoutEncoding);

	let Normalized = WithoutModifier.replace('_', "-").to_ascii_lowercase();

	if Normalized.is_empty() || Normalized == "c" || Normalized == "posix" {
		return "en".to_string();
	}

	if Normalized == "en" || Normalized.starts_with("en-") {
		return "en".to_string();
	}

	if Normalized == "zh" || Normalized.starts_with("zh-") {
		if Normalized.contains("hant")
			|| Normalized.ends_with("-tw")
			|| Normalized.ends_with("-hk")
			|| Normalized.ends_with("-mo")
		{
			return "zh-tw".to_string();
		}

		return "zh-cn".to_string();
	}

	if Normalized == "pt-br" {
		return "pt-br".to_string();
	}

	Normalized.split('-').next().unwrap_or("en").to_string()
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};
use Common::{
	Environment::Values::DTO::LogLevel::Enum as LogLevel,
	Environment::Values::DTO::UiKind::Enum as UiKind,
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;
use super::super::super::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
