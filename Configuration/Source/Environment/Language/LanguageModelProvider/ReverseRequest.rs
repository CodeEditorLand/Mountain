//! # LibraryMountain::Environment::Language::LanguageModelProvider::ReverseRequest: fn

/// Sends one reverse request to the extension host with a raw ext-host method
/// name and maps transport failures to `IPCError`.
///
/// `ReactorProviders` classification: callers pass raw non-language-feature
/// protocols (`ExtHostChatProvider$*`, `ExtHostEmbeddings$*`,
/// `ExtHostLanguageModelTools$*`, `ExtHostAiEmbeddingVector$*`,
/// `ExtHostAiSettingsSearch$*`). None maps to a `ProviderType::Enum` kind or
/// a derived catalog invocation surface, so this stays on the direct
/// `SendRequest` path instead of the provider proactor; no provider gap is
/// reported because no provider kind maps.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Method:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	let Some(RunTime) = RuntimeOf::Fn(Environment) else {
		return Err(Error_Common::Enum::IPCError {
			Description:format!(
				"{}: ApplicationRunTime is not managed; cannot reach the \
				 extension host",
				Method
			),
		});
	};

	let _ = RunTime;

	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!("{} failed: {:?}", Method, Error),
		}
	})
}

use std::sync::Arc;

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use url::Url;

use uuid::Uuid;

use Common::{
	Error::Common as Error_Common,
	LanguageModel,
	LanguageModel::DTO,
};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};

use super::RuntimeOf;
