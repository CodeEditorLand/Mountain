//! # LibraryMountain::Environment::Language::AuthenticationProvider::NotifySessionsChanged: fn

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

/// Sends `$onDidChangeAuthenticationSessions` to `cocoon-main`, logging and
/// swallowing failures.
pub(super) async fn Fn(
	ProviderID:&str,

	Added:Vec<Value>,

	Removed:Vec<Value>,
) {
	let Payload = json!({
		"added": Added,

		"providerId": ProviderID,

		"removed": Removed,
	});

	if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$onDidChangeAuthenticationSessions".to_string(),
		Payload,
	)
	.await
	{
		crate::dev_log!(
			"ipc",
			"warn: [AuthenticationProvider] session-change notification \
			 failed for '{}': {:?}",
			ProviderID,
			Error
		);
	}
}
