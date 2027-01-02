//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Reply::RemapTokenData: re-encodes a flat semantic-token `data` array from the provider legend into the extended target legend

/// Re-encodes a flat semantic-token `data` array from the provider legend into
/// the extended target legend.
pub(crate) fn Fn(Data: &[Value], Legend: &Value, Target: &Value) -> Vec<Value> {
	let ProviderTypes = LegendStrings::Fn(Legend, "tokenTypes");

	let ProviderModifiers = LegendStrings::Fn(Legend, "tokenModifiers");

	let TargetTypes = LegendStrings::Fn(Target, "tokenTypes");

	let TargetModifiers = LegendStrings::Fn(Target, "tokenModifiers");

	let mut Out = Vec::with_capacity(Data.len());

	let mut Index = 0;

	while Index + 4 < Data.len() {
		let DeltaLine = NumberOf::Fn(&Data[Index]);

		let DeltaStart = NumberOf::Fn(&Data[Index + 1]);

		let Length = NumberOf::Fn(&Data[Index + 2]);

		let TokenType = NumberOf::Fn(&Data[Index + 3]);

		let TokenModifiers = NumberOf::Fn(&Data[Index + 4]);

		if let (
			Some(DeltaLine),
			Some(DeltaStart),
			Some(Length),
			Some(TokenType),
			Some(TokenModifiers),
		) = (DeltaLine, DeltaStart, Length, TokenType, TokenModifiers)
		{
			let CanonicalType = TargetTypes
				.iter()
				.position(|Candidate| {
					Candidate.as_str()
						== ProviderTypes
							.get(TokenType as usize)
							.map(String::as_str)
							.unwrap_or("")
				})
				.or_else(|| {
					TargetTypes
						.iter()
						.position(|Candidate| Candidate.as_str() == "variable")
				})
				.unwrap_or(0) as u64;

			let mut CanonicalModifiers = 0u64;

			for (Bit, Name) in ProviderModifiers.iter().enumerate() {
				if Bit >= 64 || (TokenModifiers & (1u64 << Bit)) == 0 {
					continue;
				}

				if let Some(Canonical) = TargetModifiers
					.iter()
					.position(|Candidate| Candidate.as_str() == Name.as_str())
				{
					if Canonical < 64 {
						CanonicalModifiers |= 1u64 << Canonical;
					}
				}
			}

			Out.push(json!(DeltaLine));

			Out.push(json!(DeltaStart));

			Out.push(json!(Length));

			Out.push(json!(CanonicalType));

			Out.push(json!(CanonicalModifiers));
		} else {
			Out.extend_from_slice(&Data[Index..Index + 5]);
		}

		Index += 5;
	}

	while Index < Data.len() {
		Out.push(Data[Index].clone());

		Index += 1;
	}

	Out
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::{LegendStrings, NumberOf};
