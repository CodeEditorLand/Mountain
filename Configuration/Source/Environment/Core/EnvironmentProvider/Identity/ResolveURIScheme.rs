//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::ResolveURIScheme: resolves the product URI scheme through the `ProductRouter` identity owner `Identity::Resolve("urlProtocol")`

/// Resolves the product URI scheme through the one ProductRouter identity
/// owner (`Identity::Resolve("urlProtocol")`: runtime `ProductURLProtocol`
/// override, then the frozen product descriptor, then the generated
/// `ProductURLProtocol` identity constant), lowercased and validated.
pub fn Fn() -> String {
	let Candidate = crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("urlProtocol")
		.unwrap_or_else(|| {
			Common::Generated::ProductIdentity::ProductURLProtocol.to_string()
		});

	let Normalized = Candidate.trim().to_ascii_lowercase();

	if IsScheme::Fn(&Normalized) {
		Normalized
	} else {
		Common::Generated::ProductIdentity::ProductURLProtocol.to_string()
	}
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
	IsScheme,
};
use crate::Environment::Terminal;
