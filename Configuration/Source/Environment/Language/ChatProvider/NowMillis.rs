//! # LibraryMountain::Environment::Language::ChatProvider::NowMillis: fn

/// Current wall-clock time in milliseconds since the Unix epoch.
pub(crate) fn Fn() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

use Common::{Chat, Error::Common as Error_Common};

use async_trait::async_trait;

use serde::de::DeserializeOwned;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;
