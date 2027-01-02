//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::IsScheme: whether `Value` is a valid RFC 3986 URI scheme name; delegates to `Common::URI::Scheme::Validate::SchemeSyntax`

/// Whether `Value` is a valid RFC 3986 URI scheme name; delegates to
/// `Common::URI::Scheme::Validate::SchemeSyntax`.
pub(crate) fn Fn(Value: &str) -> bool {
	Common::URI::Scheme::Validate::SchemeSyntax(Value)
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

use super::super::super::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
