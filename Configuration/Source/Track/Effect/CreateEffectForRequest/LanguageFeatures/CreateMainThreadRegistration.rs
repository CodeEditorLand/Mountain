//! # CreateEffectForRequest::LanguageFeatures::CreateMainThreadRegistration: camelCase MainThread registration effect
//!
//! ## Contract
//!
//! - `Fn(&Value, &str) -> Option<Result<MappedEffect, String>>`: builds the
//!   registration effect for a camelCase MainThread wire, or returns `None`
//!   when the wire has no row in `MainRegistration::Const`.
//!
//! ## Limits
//!
//! - Delegates to `Support::CreateProviderEffect::Fn`; does not build the
//!   registration effect itself.

/// Builds the registration effect for a camelCase MainThread wire, or returns
/// `None` when the wire has no row in `MainRegistration::Const`.
pub fn Fn(
	Parameters:&Value,

	MethodName:&str,
) -> Option<Result<MappedEffect, String>> {

	super::MainThreadRegistration::Fn(MethodName).and_then(|ProviderKind| {
		super::Support::CreateProviderEffect::Fn(Parameters, ProviderKind)
	})
}

use serde_json::Value;

use crate::Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect;
