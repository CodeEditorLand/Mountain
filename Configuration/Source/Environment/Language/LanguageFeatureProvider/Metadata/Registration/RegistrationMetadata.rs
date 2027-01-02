//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::RegistrationMetadata: builds the aggregated registration metadata exposed to Sky

/// Builds the aggregated registration metadata exposed to Sky.
pub(crate) fn Fn(Environment: &MountainEnvironment) -> Value {
	let Providers = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders();

	let mut Ordered: Vec<(u32, ProviderRegistrationDTO)> =
		Providers.into_iter().collect();

	Ordered.sort_by_key(|(Handle, _)| *Handle);

	let mut CompletionTriggers = BBTreeSet::new();

	let mut SignatureTriggers = BBTreeSet::new();

	let mut SignatureRetriggers = BBTreeSet::new();

	let mut OnTypeTriggers = BBTreeSet::new();

	let mut DropMIMETypes = BBTreeSet::new();

	let mut DropKinds = BBTreeSet::new();

	let mut PasteMIMETypes = BBTreeSet::new();

	let mut CopyMIMETypes = BBTreeSet::new();

	let mut PasteKinds = BBTreeSet::new();

	let mut CodeActionKinds = BBTreeSet::new();

	let mut Entries = Vec::new();

	for (Handle, DTO) in Ordered {
		let mut Entry = json!({
			"handle": Handle,
			"providerType": serde_json::to_value(&DTO.ProviderType).unwrap_or(Value::Null),
			"selector": DTO.Selector.clone(),
		});

		if let Some(Options) = OptionsOf::Fn(&DTO) {
			match DTO.ProviderType {
				ProviderType::DTOProviderType::SemanticTokens
				| ProviderType::DTOProviderType::DocumentRangeSemanticTokens => {
					if let Some(Legend) = LegendOf::Fn(Options) {
						if let Some(Object) = Entry.as_object_mut() {
							Object.insert("legend".to_string(), Legend);
						}
					}
				},

				ProviderType::DTOProviderType::Completion => {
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

				ProviderType::DTOProviderType::SignatureHelp => {
					let (Triggers, Retriggers) =
						SignatureMetadataOf::Fn(Options);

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

				ProviderType::DTOProviderType::OnTypeFormatting => {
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

				ProviderType::DTOProviderType::DocumentDropEdit => {
					if let Some(Metadata) = MetadataObjectOf::Fn(Options) {
						let MIMEs =
							StringsOf::Fn(Metadata.get("dropMimeTypes"));

						let Kinds = StringsOf::Fn(
							Metadata.get("providedDropKinds").or_else(|| {
								Metadata.get("providedDropEditKinds")
							}),
						);

						for MIME in &MIMEs {
							if let Some(Text) = MIME.as_str() {
								DropMIMETypes.insert(Text.to_string());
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
								Value::Array(MIMEs),
							);

							Object.insert(
								"providedDropKinds".to_string(),
								Value::Array(Kinds),
							);
						}
					}
				},

				ProviderType::DTOProviderType::DocumentPasteEdit => {
					if let Some(Metadata) = MetadataObjectOf::Fn(Options) {
						let PasteMIMEs =
							StringsOf::Fn(Metadata.get("pasteMimeTypes"));

						let CopyMIMEs =
							StringsOf::Fn(Metadata.get("copyMimeTypes"));

						let Kinds = StringsOf::Fn(
							Metadata.get("providedPasteEditKinds"),
						);

						for MIME in &PasteMIMEs {
							if let Some(Text) = MIME.as_str() {
								PasteMIMETypes.insert(Text.to_string());
							}
						}

						for MIME in &CopyMIMEs {
							if let Some(Text) = MIME.as_str() {
								CopyMIMETypes.insert(Text.to_string());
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
								Value::Array(PasteMIMEs),
							);

							Object.insert(
								"copyMimeTypes".to_string(),
								Value::Array(CopyMIMEs),
							);

							Object.insert(
								"providedPasteEditKinds".to_string(),
								Value::Array(Kinds),
							);
						}
					}
				},

				ProviderType::DTOProviderType::CodeAction => {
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
			"dropMimeTypes": DropMIMETypes.into_iter().collect::<Vec<_>>(),
			"providedDropKinds": DropKinds.into_iter().collect::<Vec<_>>(),
		},
		"documentPasteEdit": {
			"copyMimeTypes": CopyMIMETypes.into_iter().collect::<Vec<_>>(),
			"pasteMimeTypes": PasteMIMETypes.into_iter().collect::<Vec<_>>(),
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

use bbtree::unsync::BBTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::{
	super::{
		super::{GlobalExtendedLegend, LegendOf},
		Parsing::{MetadataObjectOf, OptionsOf, StringsOf},
	},
	SignatureMetadataOf,
	TriggerCharactersOf,
};
