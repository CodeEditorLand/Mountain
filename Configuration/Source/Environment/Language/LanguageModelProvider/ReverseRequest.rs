//! # LibraryMountain::Environment::Language::LanguageModelProvider::ReverseRequest: fn

/// Sends one reverse request to the extension host with a raw ext-host method
/// name and maps transport failures to `IPCError`.
///
/// `ReactorProviders` classification: callers pass raw non-language-feature
/// protocols (`ExtHostChatProvider$*`, `ExtHostEmbeddings$*`,
/// `ExtHostLanguageModelTools$*`, `ExtHostAiEmbeddingVector$*`,
/// `ExtHostAiSettingsSearch$*`). None maps to a `ProviderType::Enum` kind.
/// Under `ReactorProviders`, a wire listed by the derived protocol catalog
/// (`Catalog::protocols()`) is admitted by
/// `ReactorProviders::Proactor::Runtime::Invoke_Protocol` with the existing
/// direct `SendRequest` as the invoker and the same timeout; a failed forward
/// keeps the `IPCError` description `"<Method> failed: <error>"`. Wires no
/// derived protocol lists keep the direct `SendRequest` path.
/// `ExtHostAiSettingsSearch$startSearch` is a manifest request on a protocol
/// with no provider-style callback and no registration API reference; it is
/// retained in the catalog through `Provider_Reverse_Request_Wires`, so it is
/// admissible here. Its actual sender, the `MainThreadLanguageModels`
/// settings-search fan-out, calls `Protocols::Settings_Search_Request`
/// directly so the cancellable branch keeps its watch signal. Notifications
/// are never sent through this helper. With the feature off every wire keeps
/// the direct path unchanged.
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

	#[cfg(feature = "ReactorProviders")]
	{
		if crate::Environment::Language::ReactorProviders::Protocols::Is_Protocol_Wire(
			Method,
		) && !crate::Environment::Language::ReactorProviders::Protocols::Is_Protocol_Notification(
			Method,
		) {
			return crate::Environment::Language::ReactorProviders::Protocols::Reverse_Request(
				Environment,

				Method,

				Parameters,

				Timeout,
			)
			.await;
		}
	}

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
