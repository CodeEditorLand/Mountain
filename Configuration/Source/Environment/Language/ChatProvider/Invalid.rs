//! # LibraryMountain::Environment::Language::ChatProvider::Invalid: fn

/// Builds an `InvalidArgument` error.
pub(crate) fn Fn(ArgumentName:&str, Reason:String) -> Error_Common::Enum {

	Error_Common::Enum::InvalidArgument {
		ArgumentName:ArgumentName.to_string(),

		Reason,
	}
}

use Common::{Chat, Error::Common as Error_Common};

use async_trait::async_trait;

use serde::de::DeserializeOwned;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;
