//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Reply::NormalizeSemanticTokenReply: re-encodes a semantic-token reply to the extended legend and adds `_legend`

/// Re-encodes a semantic-token reply to the extended legend and adds
/// `_legend`.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	Handle: Option<u32>,

	Reply: Value,
) -> Value {
	let Legend = Handle
		.and_then(|Handle| {
			Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.GetProvider(Handle)
		})
		.and_then(|DTO| OptionsOf::Fn(&DTO).and_then(LegendOf));

	let Global = GlobalExtendedLegend::Fn(Environment);

	let mut Reply = Reply;

	if let Some(Object) = Reply.as_object_mut() {
		if let Some(Legend) = Legend.as_ref() {
			if let Some(Data) = Object.get("data").and_then(Value::as_array) {
				Object.insert(
					"data".to_string(),
					Value::Array(RemapTokenData::Fn(Data, Legend, &Global)),
				);
			}

			if let Some(Value::Array(Deltas)) = Object.get("deltas") {
				let mut Remapped = Vec::with_capacity(Deltas.len());

				for Delta in Deltas {
					let mut Delta = Delta.clone();

					if let Some(DeltaObject) = Delta.as_object_mut() {
						if let Some(Data) =
							DeltaObject.get("data").and_then(Value::as_array)
						{
							DeltaObject.insert(
								"data".to_string(),
								Value::Array(RemapTokenData::Fn(
									Data, Legend, &Global,
								)),
							);
						}
					}

					Remapped.push(Delta);
				}

				Object.insert("deltas".to_string(), Value::Array(Remapped));
			}
		}

		Object.insert("_legend".to_string(), Global);
	}

	Reply
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::{
	GlobalExtendedLegend,
	Legend::LegendOf::Fn as LegendOf,
	OptionsOf,
	RemapTokenData,
};
