//! # CreateEffectForRequest::LanguageFeatures::CreateEffect: snake-case registration effect
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   resolves a registration wire from `Registration::Const` and builds the
//!   registration effect.
//!
//! ## Limits
//!
//! - A wire with no row returns `None` before an effect is built.

/// Builds the effect for a snake-case `register_*_provider` wire, or returns
/// `None` when the method has no row in `Registration::Const`.
///
/// # Errors
///
/// The effect resolves to `Err(String)` only if the provider registration
/// path reports one; a wire with no row returns `None` before an effect is
/// built.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	super::Support::ProviderOf::Fn(MethodName).and_then(|ProviderKind| {
		super::Support::CreateProviderEffect::Fn(&Parameters, ProviderKind)
	})
}

use serde_json::Value;
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
