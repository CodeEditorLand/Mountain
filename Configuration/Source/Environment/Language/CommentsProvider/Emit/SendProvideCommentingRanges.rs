//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::SendProvideCommentingRanges: fn

/// Sends `ExtHostComments$provideCommentingRanges` and returns the ranges
/// reply.
///
/// `ReactorProviders` classification: `ExtHostComments$*` is a separate
/// ext-host protocol from `ExtHostLanguageFeaturesShape`. No
/// `ProviderType::Enum` kind or derived catalog invocation surface maps to it,
/// so this stays on the direct `SendRequest` path instead of the provider
/// proactor; no provider gap is reported because no provider kind maps.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	URI:Value,
) -> Result<Value, String> {
	let Some(_RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$provideCommentingRanges".to_string(),
		json!([ControllerHandle, URI]),
		5000,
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
