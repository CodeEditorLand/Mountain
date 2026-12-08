//! Provider invocation and generic LSP feature method helper.

use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common,
	FileSystem::WriteFileBytes::Fn as WriteFileBytes,
	IPC,
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Manager;
use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Finds the best provider for a given feature and document.
pub(super) async fn get_matching_provider(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:&Url,

	feature_type:ProviderType::Enum,
) -> Result<Option<ProviderRegistrationDTO>, Common::Enum> {
	let providers = environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.lock();

	let document = environment
		.ApplicationState
		.Feature
		.Documents
		.lock()
		.get(document_uri.as_str())
		.cloned();

	match document {
		Some(doc) => {
			// Simplified selector matching - match on language identifier
			for provider in providers.values() {
				if provider.ProviderType == feature_type {
					match provider.Selector.as_array() {
						Some(selector_array) => {
							for selector in selector_array {
								match selector
									.get("language")
									.and_then(|l| l.as_str())
								{
									Some(lang) => {
										if lang == doc.LanguageIdentifier {
											dev_log!(
												"extensions",
												"Found provider with handle \
												 {} for document {}",
												provider.Handle,
												document_uri
											);

											return Ok(Some(provider.clone()));
										}
									},

									None => {},
								}
							}
						},

						None => {},
					}
				}
			}
		},

		None => {},
	}

	dev_log!(
		"extensions",
		"warn: No provider found for {:?} on document {}",
		feature_type,
		document_uri
	);

	Ok(None)
}

/// A generic helper to find the best provider, invoke it via RPC, and
/// deserialize the result.
pub(super) async fn invoke_provider<TResponse:serde::de::DeserializeOwned>(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	provider_type:ProviderType::Enum,

	document_uri:&Url,

	mut provider_arguments:Value,
) -> Result<Option<TResponse>, Common::Enum> {
	match get_matching_provider(environment, document_uri, provider_type)
		.await?
	{
		Some(provider) => {
			let rpc_method =
				format!("$provide{}", provider.ProviderType.to_string());

			let uri_components =
				json!({ "external": document_uri.to_string(), "$mid": 1 });

			let arguments_vector =
				provider_arguments.as_array_mut().ok_or_else(|| {
					Common::Enum::InvalidArgument {
						argument_name:"ProviderArguments".into(),
						reason:"Expected provider arguments to be a JSON \
						        array."
							.into(),
					}
				})?;

			let mut final_arguments_vector =
				vec![json!(provider.Handle), uri_components];

			final_arguments_vector.append(arguments_vector);

			let final_arguments = json!(final_arguments_vector);

			let ipc_provider:Arc<dyn IPC::Provider::Trait> =
				environment.Require();

			let response = ipc_provider
				.SendRequestToSideCar(
					provider.SideCarIdentifier,
					rpc_method,
					final_arguments,
					5000,
				)
				.await?;

			if response.is_null() {
				return Ok(None);
			}

			serde_json::from_value(response).map_err(|error| {
				Common::Enum::SerializationError {
					description:format!(
						"Failed to deserialize response for {:?}: {}",
						provider_type, error
					),
				}
			})
		},

		None => Ok(None),
	}
}
