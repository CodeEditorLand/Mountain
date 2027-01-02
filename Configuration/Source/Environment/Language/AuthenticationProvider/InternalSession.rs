//! # LibraryMountain::Environment::Language::AuthenticationProvider::InternalSession: builds the fake internal-provider session (`fake-session` / `fake-access-token`, account id = provider id, default account label)

/// Builds the fake internal-provider session (`fake-session` /
/// `fake-access-token`, account id = provider id, default account label).
pub(crate) fn Fn(
	ProviderID:&str,

	Scopes:&[String],
) -> Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession{
	Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession {
		ID:"fake-session".to_string(),

		AccessToken:"fake-access-token".to_string(),

		Account:Authentication::DTO::Account::AuthenticationAccount::AccountAuthenticationAccount {
			ID:ProviderID.to_string(),

			Label:"Language Models".to_string(),
		},

		Scopes:Scopes.to_vec(),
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
