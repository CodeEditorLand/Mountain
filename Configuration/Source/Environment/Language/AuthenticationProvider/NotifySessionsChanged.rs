//! # LibraryMountain::Environment::Language::AuthenticationProvider::NotifySessionsChanged: sends `$onDidChangeAuthenticationSessions` to `cocoon-main`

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
pub(crate) async fn Fn(
	ProviderID: &str,

	Added: Vec<Value>,

	Removed: Vec<Value>,
) {
	let Payload = json!({
		"added": Added,

		"providerId": ProviderID,

		"removed": Removed,
	});

	#[cfg(all(feature = "ReactorProviders", feature = "ReactorBestEffort"))]
	{
		if let Some(Detail) =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
				&crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
				"$onDidChangeAuthenticationSessions",

				Payload,
			),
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
		M!(Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$onDidChangeAuthenticationSessions".to_string(),
			Payload,
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
				"ipc",
				"warn: [AuthenticationProvider] session-change notification \
				 failed for '{}': {:?}",
				ProviderID,
				Error
			)));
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
