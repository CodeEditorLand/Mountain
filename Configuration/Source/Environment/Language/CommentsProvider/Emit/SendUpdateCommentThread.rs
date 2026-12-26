//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendUpdateCommentThread: fn

/// Sends `ExtHostComments$updateCommentThread` with the workbench
/// `CommentThreadChanges` object.
///
/// `ReactorProviders` classification: a different ext-host protocol with no
/// `ProviderType::Enum` kind or derived catalog invocation surface, so it
/// stays on the direct `SendRequest` path and reports no provider gap.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,

	Changes:Value,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$updateCommentThread".to_string(),
		json!([ControllerHandle, ThreadHandle, Changes]),
		5000,
	)
	.await
	.map(|_| ())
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
