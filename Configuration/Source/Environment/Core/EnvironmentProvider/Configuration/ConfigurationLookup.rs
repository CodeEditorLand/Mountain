//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::ConfigurationLookup: looks `Key` up as a dot path in the effective read configuration: defaults, user, workspace, folder and memory layers

/// Looks `Key` up as a dot path in the effective configuration for a
/// resource-less read: defaults + user + workspace, every open folder's
/// `.vscode/settings.json` in index order, and the in-memory `Memory` layer
/// (which wins over the disk scopes).
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Key: &str,
) -> Option<Value> {
	let Effective = crate::Environment::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead::Fn(
		Environment,

		None,
	)
	.await
	.ok()?;

	crate::Environment::ConfigurationProvider::Runtime::Lookup::DottedValue(
		&Effective, Key,
	)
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
