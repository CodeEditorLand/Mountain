//! # LibraryMountain::Environment::Language::AuthenticationProvider::SessionsFor: reads every stored session of `ProviderID` from `State`

/// Reads every stored session of `ProviderID` from `State`.
pub(crate) fn Fn(
	State:&ServiceState,

	ProviderID:&str,
) -> Result<
	Vec<Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>,

	Error_Common::ErrorCommon,

>{
	let Prefix = format!("{}/", ProviderID);

	Matching(State, |Key| Key.starts_with(&Prefix))
}

/// Reads every stored session across providers from `State`.
pub(crate) fn All(
	State:&ServiceState,
) -> Result<
	Vec<Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>,

	Error_Common::ErrorCommon,

>{
	Matching(State, |_| true)
}

/// Reads the stored sessions whose registry key matches `Matches`.
fn Matching(
	State:&ServiceState,

	Matches:impl Fn(&str) -> bool,
) -> Result<
	Vec<Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>,

	Error_Common::ErrorCommon,

>{
	let mut Sessions = Vec::new();

	for Key in State.AuthenticationSessions.Keys() {
		if !Matches(Key.as_str()) {
			continue;
		}

		let Some(Stored) = State.AuthenticationSessions.Get(&Key) else {
			continue;
		};

		Sessions.push(
			serde_json::from_value::<
				Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

			>(Stored)
			.map_err(|Error| {
				Error_Common::ErrorCommon::SerializationError {
					Description:format!(
						"AuthenticationSessions['{}']: {}",

						Key, Error
					),
				}
			})?,
		);
	}

	Ok(Sessions)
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
