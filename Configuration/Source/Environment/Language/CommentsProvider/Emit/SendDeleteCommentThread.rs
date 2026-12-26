//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendDeleteCommentThread: fn

/// Sends `ExtHostComments$deleteCommentThread`.
///
/// `ReactorProviders` classification: a fire-and-forget notification on a
/// different ext-host protocol, not a request/reply provider invocation; it
/// stays on `SendNotification`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::Dispatch::SendNotification::Fn(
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
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};

use super::super::super::RuntimeOf;
