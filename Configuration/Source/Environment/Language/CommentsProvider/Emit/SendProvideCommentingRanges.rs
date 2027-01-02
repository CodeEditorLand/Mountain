//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendProvideCommentingRanges: sends `ExtHostComments$provideCommentingRanges` and returns the ranges reply

/// Sends `ExtHostComments$provideCommentingRanges` and returns the ranges
/// reply.
///
/// `ReactorProviders` classification: `ExtHostComments$*` is a separate
/// ext-host protocol from `ExtHostLanguageFeaturesShape`; the derived protocol
/// catalog lists `ExtHostComments` with `$provideCommentingRanges`. Under
/// `ReactorProviders` the request is admitted by
/// `ReactorProviders::Proactor::Runtime::Invoke_Protocol` with the existing
/// direct `SendRequest` as the invoker and the same 5 s timeout; a forward
/// failure keeps the direct path's error text. With the feature off the
/// original `SendRequest` path is unchanged.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment: &MountainEnvironment,

	ControllerHandle: u32,

	URI: Value,
) -> Result<Value, String> {
	let Some(_RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	#[cfg(feature = "ReactorProviders")]
	{
		crate::Environment::Language::ReactorProviders::Protocols::Comments_Request(
			Environment,

			"ExtHostComments$provideCommentingRanges",

			json!([ControllerHandle, URI]),

			5000,
		)
		.await
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			"ExtHostComments$provideCommentingRanges".to_string(),
			json!([ControllerHandle, URI]),
			5000,
		)
		.await
		.map_err(|Error| format!("{:?}", Error))
	}
}

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

use super::super::super::RuntimeOf;
