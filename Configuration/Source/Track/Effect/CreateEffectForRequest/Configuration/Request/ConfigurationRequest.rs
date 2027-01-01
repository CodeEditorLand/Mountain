//! # CreateEffectForRequest::Configuration::Request::ConfigurationRequest: normalized request

/// One normalized configuration update/remove request.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration)

struct RequestConfigurationRequest
{

	/// Dotted configuration key.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) Key:
		String,

	/// Value to write; `Null` removes the key in the provider.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) Value:
		Value,

	/// Destination scope.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) Target:
		Target::Enum,

	/// Resource/language overrides forwarded to the provider.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) Overrides:
		Overrides::DTOOverrides,

	/// Whether the write is scoped to the language override block.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) ScopeToLanguage:
		Option<bool>,
}

use Common::Configuration::DTO::{Overrides, Target};

use serde_json::Value;
