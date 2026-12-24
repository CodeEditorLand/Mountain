//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::ConfigurationLookupSync: fn

/// Synchronous lookup in the merged `GlobalConfiguration` (defaults + user +
/// workspace + single-folder settings + memory). Multi-root workspaceFolder
/// layers are not applied because this projection cannot await folder reads;
/// used only by the synchronous telemetry-level helpers.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<Value> {
	let Global =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	LookupDottedValue::Fn(&Global, Key)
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
use crate::Environment::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
use super::LookupDottedValue;
