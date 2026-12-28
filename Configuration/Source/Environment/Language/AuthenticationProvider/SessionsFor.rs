//! # LibraryMountain::Environment::Language::AuthenticationProvider::SessionsFor: fn

/// Reads every stored session of `ProviderID` from `State`.
pub(crate) fn Fn(
	State:&ServiceState,

	ProviderID:&str,
) -> Result<
	Vec<Authentication::DTO::Session::AuthenticationSession::Struct>,

	Error_Common::Enum,

> {

	let Prefix = format!("{}/", ProviderID);

	let mut Sessions = Vec::new();

	for Key in State.AuthenticationSessions.Keys() {
		if !Key.starts_with(&Prefix) {
			continue;
		}

		let Some(Stored) = State.AuthenticationSessions.Get(&Key) else {
			continue;
		};

		Sessions.push(
			serde_json::from_value::<
				Authentication::DTO::Session::AuthenticationSession::Struct,

			>(Stored)
			.map_err(|Error| {
				Error_Common::Enum::SerializationError {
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
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};
