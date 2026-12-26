//! # LibraryMountain::Environment::Language::AuthenticationProvider::NotifySessionsChanged: fn

/// Sends `$onDidChangeAuthenticationSessions` to `cocoon-main`.
///
/// `ReactorProviders` classification: a fire-and-forget notification, not a
/// provider request; no request/reply invocation is fabricated for it. With
/// `ReactorProviders` and `ReactorBestEffort` compiled, the wire is submitted
/// verbatim to the bounded `ReactorBestEffort::Submit` notification proactor,
/// which retries retryable transport failures and counts delivered, failed and
/// dropped notifications; a non-accepted outcome is logged with its bounded
/// detail and kind. Otherwise the direct `SendNotification` route is kept and
/// a transport failure is logged and swallowed as before. The authentication
/// reverse *requests* (`ExtHostAuthentication$*` through `ProxyCocoon`) are
/// issued from the parent `AuthenticationProvider.rs` and are not touched here.
pub(crate) async fn Fn(ProviderID:&str, Added:Vec<Value>, Removed:Vec<Value>) {
	let Payload = json!({
		"added": Added,

		"providerId": ProviderID,

		"removed": Removed,
	});

	#[cfg(all(feature = "ReactorProviders", feature = "ReactorBestEffort"))]
	{
		let Submitted =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
				"$onDidChangeAuthenticationSessions",

				Payload,
			);

		if let Some(Detail) =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
				&Submitted,
			)

		{
			crate::dev_log!(
				"ipc",

				"warn: [AuthenticationProvider] session-change notification \
				 not accepted for '{}': {}",
				ProviderID,

				Detail
			);
		}
	}

	#[cfg(not(all(
		feature = "ReactorProviders",
		feature = "ReactorBestEffort"
	)))]
	{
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
