//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::ConfigurationTextArray: fn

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
use crate::Environment::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
use super::ConfigurationLookup;

/// Reads a string-array configuration value.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<Vec<String>> {
	ConfigurationLookup::Fn(Environment, Key).await.and_then(|Each| {
		Each.as_array().map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
	})
}
