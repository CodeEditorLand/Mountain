//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveURIScheme: fn

/// Resolves the product URI scheme from `ProductURLProtocol` (runtime env
/// overrides the generated environment table), lowercased and validated,
/// falling back to the generated `ProductUrlProtocol` identity constant.
pub fn Fn() -> String {
	let Candidate = crate::LandFixTier::Resolve("ProductUrlProtocol")
		.unwrap_or_else(|| {
			Common::Generated::ProductIdentity::ProductUrlProtocol.to_string()
		});

	let Normalized = Candidate.trim().to_ascii_lowercase();

	if IsScheme::Fn(&Normalized) {
		Normalized
	} else {
		Common::Generated::ProductIdentity::ProductUrlProtocol.to_string()
	}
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
	IsScheme,
};
use crate::Environment::Terminal;
