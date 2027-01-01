//! # CreateEffectForRequest::LanguageFeatures::Support::ProviderOf: snake-case provider lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<ProviderType::DTOProviderType>`: looks up the provider kind
//!   registered under `MethodName` in the generated `Registration::Const` table
//!   (Maintain Codegen LanguageFeatureSurface).
//!
//! ## Limits
//!
//! - Table lookup only; non-language legacy wires are resolved by
//!   `Registration::Provider`.

/// Looks up the provider kind registered under `MethodName` in
/// `Registration::Const`.
pub fn Fn(MethodName:&str) -> Option<ProviderType::DTOProviderType> {

	for (Wire, Kind) in super::super::Registration::Const {
		if *Wire == MethodName {
			return Some(*Kind);
		}
	}

	None
}

use Common::LanguageFeature::DTO::ProviderType;
