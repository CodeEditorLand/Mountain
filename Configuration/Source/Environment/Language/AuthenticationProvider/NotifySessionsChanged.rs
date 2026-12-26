//! # LibraryMountain::Environment::Language::AuthenticationProvider::NotifySessionsChanged: fn

/// Sends `$onDidChangeAuthenticationSessions` to `cocoon-main`, logging and
/// swallowing failures.
///
/// `ReactorProviders` classification: a fire-and-forget notification, not a
/// provider invocation. The authentication reverse *requests*
/// (`ExtHostAuthentication$*` through `ProxyCocoon`) are issued from the
/// parent `AuthenticationProvider.rs`, outside this helper directory, and are
/// not touched here.
pub(crate) async fn Fn(ProviderID:&str, Added:Vec<Value>, Removed:Vec<Value>) {
	if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$onDidChangeAuthenticationSessions".to_string(),
		json!({
			"added": Added,

			"providerId": ProviderID,

			"removed": Removed,
		}),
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
