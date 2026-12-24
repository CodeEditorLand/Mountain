//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveUriScheme: fn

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
use super::super::IsScheme;

/// Resolves the product URI scheme from `ProductUrlProtocol` (runtime env
/// overrides the generated environment table), lowercased and validated,
/// falling back to `fiddee`.
pub fn Fn() -> String {
	let Candidate = crate::LandFixTier::Resolve("ProductUrlProtocol")
		.unwrap_or_else(|| "fiddee".to_string());

	let Normalized = Candidate.trim().to_ascii_lowercase();

	if IsScheme::Fn(&Normalized) { Normalized } else { "fiddee".to_string() }
}
