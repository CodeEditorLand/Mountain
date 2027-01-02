//! # LibraryMountain::Environment::Language::AuthenticationProvider::StoreInternalSession: stores a synthesized internal-provider session, notifies Cocoon and re-evaluates the chat model access list

/// Stores a synthesized internal-provider session, notifies Cocoon and
/// re-evaluates the chat model access list.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ProviderID: &str,

	Session:&Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,
) -> Result<Value, Error_Common::ErrorCommon> {
	let Serialized = SerializeSession::Fn(Session)?;

	crate::MainThreadWrite!(
		Environment
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.AuthenticationSessions,
		Insert(SessionKey::Fn(ProviderID, &Session.ID), Serialized.clone())
	);

	NotifySessionsChanged::Fn(ProviderID, vec![Serialized.clone()], Vec::new())
		.await;

	crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
		Environment,

		ProviderID,
	)
	.await;

	Ok(Serialized)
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

use super::NotifySessionsChanged;

use super::SerializeSession;

use super::SessionKey;
