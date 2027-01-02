//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendDeleteCommentThread: sends `ExtHostComments$deleteCommentThread`

/// Sends `ExtHostComments$deleteCommentThread`.
///
/// `ReactorProviders` classification: the transport manifest lists
/// `Reverse/ExtHostComments$deleteCommentThread/Notification`, so this is a
/// fire-and-forget notification, not a request/reply provider invocation.
/// `ReactorProviders::Proactor::Runtime::Invoke_Protocol` admits requests
/// only; fabricating a request for this route would change its wire semantics.
/// It therefore stays on the direct `SendNotification` path, which already
/// returns an explicit `Result` with the transport error text. Unlike the
/// fire-and-forget model/auth/secret pushes, this state-changing notification
/// keeps its caller-visible failure: its caller in `MainThreadServices`
/// (`deleteCommentThread`) logs the returned error as a warning, and queuing
/// it through `ReactorBestEffort` would turn an immediate transport refusal
/// into an accepted `Ok(())`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment: &MountainEnvironment,

	ControllerHandle: u32,

	ThreadHandle: u32,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostComments$deleteCommentThread".to_string(),
		json!([ControllerHandle, ThreadHandle]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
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
