//! # CreateEffectForRequest::Configuration::Request::ConfigurationUpdateRequestOf: update shape detector

/// Parses `Configuration.Update` from either the MainThreadConfiguration or the
/// legacy wire shape.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(
	Parameters:&Value,
) -> ConfigurationRequest {

	if Parameters.is_object() {
		return LegacyRequestOf(Parameters);
	}

	let MainThreadShape = Parameters
		.get(0)
		.is_some_and(|Each| Each.is_number() || Each.is_null());

	if !MainThreadShape {
		return LegacyRequestOf(Parameters);
	}

	// The extHost sends five positional arguments for
	// `$updateConfigurationOption` and four for `$removeConfigurationOption`;
	// a four-element payload whose last entry is an object is an update with
	// omitted trailing flags. A two-element payload is always a remove, and a
	// three-element payload whose last entry is an overrides-only object (or
	// null) is a remove with omitted trailing flags.
	let Length = Parameters.as_array().map(|Each| Each.len()).unwrap_or(0);

	let Remove = match Length {
		2 => true,

		3 => {
			Parameters.get(2).is_some_and(|Each| {
				Each.is_null()

					|| Each.as_object().is_some_and(|Object| {
						!Object.is_empty()

							&& Object.keys().all(|Key| {
								matches!(
									Key.as_str(),

									"resource"
										| "overrideIdentifier"
										| "_resource"
										| "_overrideIdentifier"
								)
							})
					})
			})
		},

		4 => !Parameters.get(3).is_some_and(|Each| Each.is_object()),

		_ => false,
	};

	MainThreadRequestOf(Parameters, Remove)
}

use serde_json::Value;

use super::{
	ConfigurationRequest::RequestConfigurationRequest as ConfigurationRequest,
	LegacyRequestOf::Fn as LegacyRequestOf,
	MainThreadRequestOf::Fn as MainThreadRequestOf,
};
