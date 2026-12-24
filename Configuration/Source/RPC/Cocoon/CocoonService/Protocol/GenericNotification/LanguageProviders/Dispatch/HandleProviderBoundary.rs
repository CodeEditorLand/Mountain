//! # LanguageProviders::Dispatch::HandleProviderBoundary: provider boundary persistence
//!
//! ## Contract
//!
//! - `Fn(Method, Params, Environment) -> bool`: persists the extHost handle for
//!   decoration and text-document-content providers and removes it on the
//!   matching `unregister*` method; returns `true` when `Method` is one of the
//!   decoration or text-content provider boundary methods.
//!
//! ## Limits
//!
//! - Does not validate the handle or scheme; a payload with no readable handle
//!   is logged and acknowledged without storing anything.

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};

use super::HandleOf::Fn as HandleOf;
use super::LabelOf::Fn as LabelOf;
use super::SchemeOf::Fn as SchemeOf;
use super::ExtensionOf::Fn as ExtensionOf;

/// Persists or removes a decoration/text-content provider handle.
///
/// Returns `true` when `Method` is one of the decoration or text-content
/// provider boundary methods.
pub fn Fn(
	Method:&str,

	Params:&Value,

	Environment:&MountainEnvironment,
) -> bool {
	let IsDecorationRegister = matches!(
		Method,
		"registerDecorationProvider"
			| "registerFileDecorationProvider"
			| "register_file_decoration_provider"
			| "register_decoration_provider"
			| "MainThreadDecorationsShape.registerDecorationProvider"
	);

	let IsDecorationUnregister = matches!(
		Method,
		"unregisterDecorationProvider"
			| "unregisterFileDecorationProvider"
			| "unregister_file_decoration_provider"
			| "unregister_decoration_provider"
			| "MainThreadDecorationsShape.unregisterDecorationProvider"
	);

	let IsTextRegister = matches!(
		Method,
		"registerTextContentProvider"
			| "registerTextDocumentContentProvider"
			| "register_text_document_content_provider"
			| "register_text_content_provider"
			| "MainThreadDocumentContentProvidersShape.registerTextContentProvider"
	);

	let IsTextUnregister = matches!(
		Method,
		"unregisterTextContentProvider"
			| "unregisterTextDocumentContentProvider"
			| "unregister_text_document_content_provider"
			| "unregister_text_content_provider"
			| "MainThreadDocumentContentProvidersShape.unregisterTextContentProvider"
	);

	if !(IsDecorationRegister
		|| IsDecorationUnregister
		|| IsTextRegister
		|| IsTextUnregister)
	{
		return false;
	}

	let Some(Handle) = HandleOf(Params) else {
		dev_log!(
			"extensions",
			"[LanguageFeatures] provider boundary '{}' carried no readable \
			 handle; ignoring",
			Method
		);

		return true;
	};

	if IsDecorationUnregister || IsTextUnregister {
		Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProvider(Handle);

		return true;
	}

	let ProviderKind = match IsDecorationRegister {
		true => ProviderType::Enum::FileDecoration,

		false => ProviderType::Enum::TextDocumentContent,
	};

	let Dto = match IsDecorationRegister {
		true => {
			ProviderRegistrationDTO {
				ExtensionIdentifier:json!(LabelOf(Params)),

				Handle,

				Options:Some(Params.clone()),

				ProviderType:ProviderKind,

				Selector:json!([{ "language": "*" }]),

				SideCarIdentifier:"cocoon-main".to_string(),
			}
		},

		false => {
			let Scheme = SchemeOf(Params);

			let Selector = match Scheme.is_empty() {
				true => json!([{ "language": "*" }]),

				false => {
					json!([{ "language": "*", "scheme": Scheme.clone() }])
				},
			};

			ProviderRegistrationDTO {
				ExtensionIdentifier:json!(ExtensionOf(Params)),

				Handle,

				Options:Some(json!({ "scheme": Scheme })),

				ProviderType:ProviderKind,

				Selector,

				SideCarIdentifier:"cocoon-main".to_string(),
			}
		},
	};

	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, Dto);

	dev_log!(
		"extensions",
		"[LanguageFeatures] stored {:?} provider handle={}",
		ProviderKind,
		Handle
	);

	true
}
