//! # LibraryMountain::Environment::Language::AuthenticationProvider::SerializeSession: serializes one session DTO for storage or return

/// Serializes one session DTO for storage or return.
pub(crate) fn Fn(
	Session:&Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,
) -> Result<Value, Error_Common::ErrorCommon> {
	serde_json::to_value(Session).map_err(|Error| {
		Error_Common::ErrorCommon::SerializationError {
			Description: format!("AuthenticationSession: {}", Error),
		}
	})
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
