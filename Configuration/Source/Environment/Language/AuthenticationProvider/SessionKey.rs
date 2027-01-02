//! # LibraryMountain::Environment::Language::AuthenticationProvider::SessionKey: builds the session registry key `ProviderID/SessionID`

/// Builds the session registry key `ProviderID/SessionID`. Shared with the
/// authentication effect, which used to carry an identical copy.
pub(crate) fn Fn(ProviderID: &str, SessionID: &str) -> String {
	format!("{}/{}", ProviderID, SessionID)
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
