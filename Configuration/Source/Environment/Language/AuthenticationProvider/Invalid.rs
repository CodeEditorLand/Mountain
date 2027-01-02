//! # LibraryMountain::Environment::Language::AuthenticationProvider::Invalid: builds an `InvalidArgument` error

/// Builds an `InvalidArgument` error.
pub(crate) fn Fn(
	ArgumentName: &str,

	Reason: String,
) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::InvalidArgument {
		ArgumentName: ArgumentName.to_string(),

		Reason,
	}
}

use std::sync::Arc;

use Common::{Authentication, Error::Common as Error_Common, IPC::DTO::Target};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};
