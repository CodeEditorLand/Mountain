//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::ConfigurationText: reads a non-empty string configuration value

/// Reads a non-empty string configuration value.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Key: &str,
) -> Option<String> {
	ConfigurationLookup::Fn(Environment, Key)
		.await
		.and_then(|Each| Each.as_str().map(str::to_string))
		.filter(|Each| !Each.is_empty())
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

use crate::Environment::{
	MountainEnvironment::{MountainEnvironment, SubscriptionProvider},
	Terminal,
};
use super::ConfigurationLookup;
