//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendUpdateCommentThread: sends `ExtHostComments$updateCommentThread` with the workbench `CommentThreadChanges` object

/// Sends `ExtHostComments$updateCommentThread` with the workbench
/// `CommentThreadChanges` object.
///
/// `ReactorProviders` classification: `ExtHostComments` is a derived protocol
/// descriptor listing `$updateCommentThread` as a manifest request. Under
/// `ReactorProviders` the request is admitted by
/// `ReactorProviders::Proactor::Runtime::Invoke_Protocol` through
/// `Protocols::Comments_Request` with the existing direct `SendRequest` as the
/// invoker and the same 5 s timeout; a forward failure keeps the direct path's
/// error text. With the feature off the original `SendRequest` path is
/// unchanged.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment: &MountainEnvironment,

	ControllerHandle: u32,

	ThreadHandle: u32,

	Changes: Value,
) -> Result<(), String> {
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

			"ExtHostComments$updateCommentThread",

			json!([ControllerHandle, ThreadHandle, Changes]),

			5000,
		)
		.await
		.map(|_| ())
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			"ExtHostComments$updateCommentThread".to_string(),
			json!([ControllerHandle, ThreadHandle, Changes]),
			5000,
		)
		.await
		.map(|_| ())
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
