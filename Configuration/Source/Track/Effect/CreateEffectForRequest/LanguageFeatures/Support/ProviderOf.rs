//! # CreateEffectForRequest::LanguageFeatures::Support::ProviderOf: snake-case provider lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<ProviderType::Enum>`: looks up the provider kind
//!   registered under `MethodName` in `Registration::Const`.
//!
//! ## Limits
//!
//! - Table lookup only.

use Common::LanguageFeature::DTO::ProviderType;

/// Looks up the provider kind registered under `MethodName` in
/// `Registration::Const`.
pub fn Fn(MethodName:&str) -> Option<ProviderType::Enum> {
	for (Wire, Kind) in super::super::Registration::Const {
		if *Wire == MethodName {
			return Some(*Kind);
		}
	}

	None
}
