//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::RegistrationMetadata: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::super::{GlobalExtendedLegend, LegendOf};
use super::super::Parsing::{MetadataObjectOf, OptionsOf, StringsOf};
use super::SignatureMetadataOf;
use super::TriggerCharactersOf;

/// Builds the aggregated registration metadata exposed to Sky.
pub(crate) fn Fn(Environment:&MountainEnvironment) -> Value {
	let Providers = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders();

	let mut Ordered:Vec<(u32, ProviderRegistrationDTO)> =
		Providers.into_iter().collect();

	Ordered.sort_by_key(|(Handle, _)| *Handle);

	let mut CompletionTriggers = BTreeSet::new();

	let mut SignatureTriggers = BTreeSet::new();

	let mut SignatureRetriggers = BTreeSet::new();

	let mut OnTypeTriggers = BTreeSet::new();

	let mut DropMimeTypes = BTreeSet::new();

	let mut DropKinds = BTreeSet::new();

	let mut PasteMimeTypes = BTreeSet::new();

	let mut CopyMimeTypes = BTreeSet::new();

	let mut PasteKinds = BTreeSet::new();

	let mut CodeActionKinds = BTreeSet::new();

	let mut Entries = Vec::new();

	for (Handle, Dto) in Ordered {
		let ProviderTypeJson =
			serde_json::to_value(&Dto.ProviderType).unwrap_or(Value::Null);

		let mut Entry = json!({
			"handle": Handle,
			"providerType": ProviderTypeJson,
			"selector": Dto.Selector.clone(),
		});

		if let Some(Options) = OptionsOf::Fn(&Dto) {
			match Dto.ProviderType {
				ProviderType::Enum::SemanticTokens
				| ProviderType::Enum::DocumentRangeSemanticTokens => {
					if let Some(Legend) = LegendOf::Fn(Options) {
						if let Some(Object) = Entry.as_object_mut() {
							Object.insert("legend".to_string(), Legend);
						}
					}
				},

				ProviderType::Enum::Completion => {
					let Triggers = TriggerCharactersOf::Fn(Options);

					for Trigger in &Triggers {
						if let Some(Text) = Trigger.as_str() {
							CompletionTriggers.insert(Text.to_string());
						}
					}

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"triggerCharacters".to_string(),
							Value::Array(Triggers),
						);
					}
				},

				ProviderType::Enum::SignatureHelp => {
					let (Triggers, Retriggers) = SignatureMetadataOf::Fn(Options);

					for Trigger in &Triggers {
						if let Some(Text) = Trigger.as_str() {
							SignatureTriggers.insert(Text.to_string());
						}
					}

					for Retrigger in &Retriggers {
						if let Some(Text) = Retrigger.as_str() {
							SignatureRetriggers.insert(Text.to_string());
						}
					}

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"triggerCharacters".to_string(),
							Value::Array(Triggers),
						);

						Object.insert(
							"retriggerCharacters".to_string(),
							Value::Array(Retriggers),
						);
					}
				},

				ProviderType::Enum::OnTypeFormatting => {
					let Triggers = TriggerCharactersOf::Fn(Options);

					for Trigger in &Triggers {
						if let Some(Text) = Trigger.as_str() {
							OnTypeTriggers.insert(Text.to_string());
						}
					}

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"triggerCharacters".to_string(),
							Value::Array(Triggers),
						);
					}
				},

				ProviderType::Enum::DocumentDropEdit => {
					if let Some(Metadata) = MetadataObjectOf::Fn(Options) {
						let Mimes = StringsOf::Fn(Metadata.get("dropMimeTypes"));

						let Kinds = StringsOf::Fn(
							Metadata.get("providedDropKinds").or_else(|| {
								Metadata.get("providedDropEditKinds")
							}),
						);

						for Mime in &Mimes {
							if let Some(Text) = Mime.as_str() {
								DropMimeTypes.insert(Text.to_string());
							}
						}

						for Kind in &Kinds {
							if let Some(Text) = Kind.as_str() {
								DropKinds.insert(Text.to_string());
							}
						}

						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"dropMimeTypes".to_string(),
								Value::Array(Mimes),
							);

							Object.insert(
								"providedDropKinds".to_string(),
								Value::Array(Kinds),
							);
						}
					}
				},

				ProviderType::Enum::DocumentPasteEdit => {
					if let Some(Metadata) = MetadataObjectOf::Fn(Options) {
						let PasteMimes =
							StringsOf::Fn(Metadata.get("pasteMimeTypes"));

						let CopyMimes =
							StringsOf::Fn(Metadata.get("copyMimeTypes"));

						let Kinds =
							StringsOf::Fn(Metadata.get("providedPasteEditKinds"));

						for Mime in &PasteMimes {
							if let Some(Text) = Mime.as_str() {
								PasteMimeTypes.insert(Text.to_string());
							}
						}

						for Mime in &CopyMimes {
							if let Some(Text) = Mime.as_str() {
								CopyMimeTypes.insert(Text.to_string());
							}
						}

						for Kind in &Kinds {
							if let Some(Text) = Kind.as_str() {
								PasteKinds.insert(Text.to_string());
							}
						}

						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"pasteMimeTypes".to_string(),
								Value::Array(PasteMimes),
							);

							Object.insert(
								"copyMimeTypes".to_string(),
								Value::Array(CopyMimes),
							);

							Object.insert(
								"providedPasteEditKinds".to_string(),
								Value::Array(Kinds),
							);
						}
					}
				},

				ProviderType::Enum::CodeAction => {
					if let Some(Metadata) = MetadataObjectOf::Fn(Options) {
						let Kinds = StringsOf::Fn(
							Metadata
								.get("providedCodeActionKinds")
								.or_else(|| Metadata.get("providedKinds")),
						);

						for Kind in &Kinds {
							if let Some(Text) = Kind.as_str() {
								CodeActionKinds.insert(Text.to_string());
							}
						}

						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"providedCodeActionKinds".to_string(),
								Value::Array(Kinds),
							);
						}
					}
				},

				_ => {},
			}
		}

		Entries.push(Entry);
	}

	json!({
		"codeAction": {
			"providedCodeActionKinds": CodeActionKinds.into_iter().collect::<Vec<_>>(),
		},
		"completion": {
			"triggerCharacters": CompletionTriggers.into_iter().collect::<Vec<_>>(),
		},
		"documentDropEdit": {
			"dropMimeTypes": DropMimeTypes.into_iter().collect::<Vec<_>>(),
			"providedDropKinds": DropKinds.into_iter().collect::<Vec<_>>(),
		},
		"documentPasteEdit": {
			"copyMimeTypes": CopyMimeTypes.into_iter().collect::<Vec<_>>(),
			"pasteMimeTypes": PasteMimeTypes.into_iter().collect::<Vec<_>>(),
			"providedPasteEditKinds": PasteKinds.into_iter().collect::<Vec<_>>(),
		},
		"legend": GlobalExtendedLegend::Fn(Environment),
		"onTypeFormatting": {
			"triggerCharacters": OnTypeTriggers.into_iter().collect::<Vec<_>>(),
		},
		"providers": Entries,
		"signatureHelp": {
			"retriggerCharacters": SignatureRetriggers.into_iter().collect::<Vec<_>>(),
			"triggerCharacters": SignatureTriggers.into_iter().collect::<Vec<_>>(),
		},
	})
}
