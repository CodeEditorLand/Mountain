//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::SessionIdentifier: static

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

/// Process-lifetime session identifier.
pub(crate) static Const:OnceLock<String> = OnceLock::new();
