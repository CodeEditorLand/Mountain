//! # CreateEffectForRequest::LanguageFeatures::Support::CreateProviderEffect: provider registration effect
//!
//! ## Contract
//!
//! - `Fn(&Value, ProviderType::DTOProviderType) -> Option<Result<MappedEffect, String>>`:
//!   builds the registration effect for `ProviderKind` from either the object
//!   notification shape or the positional MainThread shape.
//! - Stores the provider under the extension-host handle with sidecar
//!   `"cocoon-main"` and mirrors the provider in the resolve lifecycle.
//!
//! ## Limits
//!
//! - Does not validate the wire name; callers resolve the provider kind first.

/// Builds the registration effect for `ProviderKind` from either the object
/// notification shape or the positional MainThread shape.
///
/// The provider is stored under the extension-host handle so reverse
/// `$provide*` calls carry the handle Cocoon registered.
pub fn Fn(
	Parameters:&Value,

	ProviderKind:ProviderType::DTOProviderType,
) -> Option<Result<MappedEffect, String>> {

	let (Handle, Selector, ExtensionID, Options) = match Parameters {
		Value::Object(Object) => {
			let ExtensionID = Object
				.get("extension_id")
				.or_else(|| Object.get("extensionId"))
				.cloned()
				.unwrap_or(json!(""));

			let Options = Object.get("options").cloned();

			(
				Object.get("handle").and_then(Value::as_u64).unwrap_or(0)
					as u32,

				super::Shapes::SelectorOf::Fn(
					Object
						.get("language_selector")
						.or_else(|| Object.get("selector"))
						.cloned()
						.unwrap_or(Value::Null),
				),

				ExtensionID,

				Options,
			)
		},

		Value::Array(Items) => {
			let Handle =
				Items.first().and_then(Value::as_u64).unwrap_or(0) as u32;

			let Selector = super::Shapes::SelectorOf::Fn(
				Items.get(1).cloned().unwrap_or(Value::Null),
			);

			// Extension ids are dotted identifiers (`publisher.name`); the
			// registration argument position varies by provider, so scan the
			// remaining string arguments for the first dotted identifier.
			let ExtensionID = Items
				.iter()
				.skip(2)
				.filter_map(Value::as_str)
				.find(|Text| {
					Text.contains('.')

						&& !Text.contains(' ')

						&& !Text.contains('/')

						&& !Text.contains('\\')
				})
				.map(|Text| json!(Text))
				.unwrap_or(json!(""));

			(
				Handle,

				Selector,

				ExtensionID,

				match Items.len() > 2 {
					true => Some(json!({ "arguments": Items })),

					false => None,
				},
			)
		},

		_ => (0, json!("*"), json!(""), None),
	};

	effect!(run_time, {
		let DTO = ProviderRegistrationDTO {
			ExtensionIdentifier:ExtensionID,
			Handle,
			Options,
			ProviderType:ProviderKind,
			Selector,
			SideCarIdentifier:"cocoon-main".to_string(),
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		run_time
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, DTO);

		#[cfg(feature = "ReactorExtensionState")]
		run_time
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, DTO)
			.await;

		if let Some(LifecycleKind) =
			Lifecycle::Types::Kind::TypesKindEnum::FromProvider(ProviderKind)

		{
			Lifecycle::Registry::Lifecycle::ProviderRegistered::Fn(
				Handle,

				LifecycleKind,
			);
		}

		dev_log!(
			"extensions",

			"[LanguageFeatures] registered {:?} provider handle={}",

			ProviderKind,

			Handle
		);

		Ok(json!(Handle))
	})
}

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	dev_log,
};
