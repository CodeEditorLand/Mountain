//! # CreateEffectForRequest::LanguageFeatures::MainThreadRegistration: camelCase MainThread wire lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<ProviderType::Enum>`: looks up the provider kind for
//!   a camelCase MainThread registration wire in `MainRegistration::Const`.
//!
//! ## Limits
//!
//! - Table lookup only.

use Common::LanguageFeature::DTO::ProviderType;

/// Looks up the provider kind for a camelCase MainThread registration wire.
pub fn Fn(MethodName:&str) -> Option<ProviderType::Enum> {
	for (Wire, Kind) in super::MainRegistration::Const {
		if *Wire == MethodName {
			return Some(*Kind);
		}
	}

	None
}
