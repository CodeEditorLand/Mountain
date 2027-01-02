//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::NormalizeLanguage: normalizes one locale identifier to the VS Code language-pack spelling used by `ExtHostInitData.environment.appLanguage`

/// Normalizes one locale identifier to the VS Code language-pack spelling used
/// by `ExtHostInitData.environment.appLanguage`. Delegates to the shared
/// `Common::Localization::NormalizeLanguage` owner.
pub fn Fn(Raw: &str) -> String { Common::Localization::NormalizeLanguage(Raw) }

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
