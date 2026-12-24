//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::LookupDottedValue: fn

/// Looks `Key` up as a dot path in `Root`; `Null` counts as absent.
pub(crate) fn Fn(Root:&Value, Key:&str) -> Option<Value> {
	let mut Current = Root;

	for Segment in Key.split('.') {
		Current = Current.get(Segment)?;
	}

	if Current.is_null() { None } else { Some(Current.clone()) }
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
