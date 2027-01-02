//! # LibraryMountain::Environment::Language::AuthenticationProvider::ScopesMatch: reports whether `Session` grants every requested scope

/// Reports whether `Session` grants every requested scope.
pub(crate) fn Fn(
	Session:&Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

	Requested: &[String],
) -> bool {
	Requested.iter().all(|Scope| Session.Scopes.contains(Scope))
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
