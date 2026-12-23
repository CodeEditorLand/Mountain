//! # LibraryMountain::Environment::LanguageFeatureProvider::Metadata: registration metadata and semantic-token legend
//!
//! ## Contract
//!
//! - `CanonicalTokenTypes` / `CanonicalTokenModifiers` are the fixed legend
//!   shared by Mountain's semantic-token re-encoding and Sky's wildcard
//!   semantic-token providers. The order is part of the wire contract.
//! - `RegistrationMetadata(<Environment>) -> Value` reads every
//!   `ProviderRegistrationDTO` in
//!   `ApplicationState.Extension.ProviderRegistration.LanguageProviders` and
//!   aggregates the registration options: semantic-token legends, completion /
//!   signature-help / on-type trigger characters, document-drop and
//!   document-paste mime types and edit kinds, and code-action kinds. The
//!   reply is deterministic (providers sorted by handle, unions sorted); its
//!   aggregate `legend` appends any custom semantic-token types/modifiers
//!   contributed by providers to the canonical names.
//! - `NormalizeSemanticTokenReply(<Environment>, <Handle>, <Reply>) -> Value`
//!   re-encodes a full or delta semantic-token reply from the provider's own
//!   legend (`Options.arguments[2]` or `Options.legend`) into one process-wide
//!   extended legend (the canonical types/modifiers followed by every
//!   provider-specific type/modifier not already present, providers ordered by
//!   handle) and adds `_legend` so Sky can expose `getLegend()`. Custom token
//!   types and modifiers therefore round-trip instead of collapsing to
//!   `variable`/being dropped; a token type name absent from both legends
//!   still maps to `variable`.
//! - `MUST` tolerate missing or malformed options: a provider without a
//!   legend leaves its token data untouched and still receives `_legend`.
//!
//! ## Limits
//!
//! - Custom semantic-token types are appended to the canonical list in the
//!   process-wide legend used by both the reply's `_legend` and
//!   `RegistrationMetadata`'s aggregate `legend` (canonical names first, then
//!   provider handle order), so metadata refreshes stay index-compatible with
//!   remapped token data. Semantic-token modifier bitmasks are 64-bit, so
//!   provider modifiers beyond the 64th bit position (or appended past 64
//!   total modifiers) cannot be represented and are dropped.
//! - Metadata is read from `ProviderRegistrationDTO.Options`, which stores the
//!   MainThread positional arguments under `arguments` for camelCase
//!   registrations; the snake-case/gRPC registration paths persist the payload
//!   (or its `options` object) as `Options` when the sender supplied it.
//! - The typed gRPC `RegisterProviderRequest` proto has no options field, so
//!   the `Provider/Register*` handlers still persist `Options: None`; the
//!   snake-case notification and the JSON `RegisterLanguageProvider` path are
//!   the ones that carry options.
//!
//! Cohesive mechanism: this module owns option parsing and legend translation.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Canonical semantic-token types shared with Sky's `getLegend()`.
pub(crate) const CanonicalTokenTypes:&[&str] = &[
	"namespace",
	"type",
	"class",
	"enum",
	"interface",
	"struct",
	"typeParameter",
	"parameter",
	"variable",
	"property",
	"enumMember",
	"decorator",
	"event",
	"function",
	"method",
	"macro",
	"label",
	"comment",
	"string",
	"keyword",
	"number",
	"regexp",
	"operator",
	"member",
];

/// Canonical semantic-token modifiers shared with Sky's `getLegend()`.
pub(crate) const CanonicalTokenModifiers:&[&str] = &[
	"declaration",
	"definition",
	"readonly",
	"static",
	"deprecated",
	"abstract",
	"async",
	"modification",
	"documentation",
	"defaultLibrary",
];

/// Returns the canonical legend as a JSON object.
pub(crate) fn CanonicalLegend() -> Value {
	json!({
		"tokenModifiers": CanonicalTokenModifiers,
		"tokenTypes": CanonicalTokenTypes,
	})
}

/// Returns the provider's `Options` object.
fn OptionsOf(Dto:&ProviderRegistrationDTO) -> Option<&Value> {
	Dto.Options.as_ref()
}

/// Returns the positional `arguments` array stored by the MainThread
/// registration effect.
fn ArgumentsOf(Options:&Value) -> Option<&Vec<Value>> {
	Options.get("arguments").and_then(Value::as_array)
}

/// Reads one positional registration argument.
fn ArgumentAt(Options:&Value, Index:usize) -> Option<&Value> {
	ArgumentsOf(Options).and_then(|Arguments| Arguments.get(Index))
}

/// Reads a string array into a JSON array.
fn StringsOf(Value:Option<&Value>) -> Vec<Value> {
	match Value {
		Some(Value::Array(Items)) => Items
			.iter()
			.filter_map(|Item| Item.as_str().map(|Text| json!(Text)))
			.collect(),

		_ => Vec::new(),
	}
}

/// Reads the semantic-token legend from registration options.
fn LegendOf(Options:&Value) -> Option<Value> {
	let Candidate = ArgumentAt(Options, 2)
		.filter(|Value| {
			Value.get("tokenTypes").is_some()
				|| Value.get("tokenModifiers").is_some()
		})
		.or_else(|| {
			Options.get("legend").filter(|Value| {
				Value.get("tokenTypes").is_some()
					|| Value.get("tokenModifiers").is_some()
			})
		})
		.or_else(|| {
			if Options.get("tokenTypes").is_some()
				|| Options.get("tokenModifiers").is_some()
			{
				Some(Options)
			} else {
				None
			}
		})?;

	Some(Candidate.clone())
}

/// Reads the completion/on-type trigger-character array.
fn TriggerCharactersOf(Options:&Value) -> Vec<Value> {
	let Candidate = ArgumentAt(Options, 2).or_else(|| {
		Options
			.get("triggerCharacters")
			.or_else(|| Options.get("autoFormatTriggerCharacters"))
			.or_else(|| {
				Options
					.get("metadata")
					.and_then(|Metadata| Metadata.get("triggerCharacters"))
			})
	});

	StringsOf(Candidate)
}

/// Reads signature-help trigger and retrigger characters.
fn SignatureMetadataOf(Options:&Value) -> (Vec<Value>, Vec<Value>) {
	let Candidate = ArgumentAt(Options, 2)
		.or_else(|| Options.get("metadata"))
		.or_else(|| {
			if Options.get("triggerCharacters").is_some()
				|| Options.get("retriggerCharacters").is_some()
			{
				Some(Options)
			} else {
				None
			}
		});

	match Candidate {
		Some(Value::Array(_)) => (StringsOf(Candidate), Vec::new()),

		Some(Value::Object(Object)) => (
			StringsOf(Object.get("triggerCharacters")),
			StringsOf(Object.get("retriggerCharacters")),
		),

		_ => (Vec::new(), Vec::new()),
	}
}

/// Reads an object-shaped metadata argument at index 2 or `metadata`.
fn MetadataObjectOf(Options:&Value) -> Option<&serde_json::Map<String, Value>> {
	ArgumentAt(Options, 2)
		.and_then(Value::as_object)
		.or_else(|| {
			Options
				.get("metadata")
				.and_then(Value::as_object)
		})
		.or_else(|| {
			if Options.is_object() && ArgumentsOf(Options).is_none() {
				Options.as_object()
			} else {
				None
			}
		})
}

/// Parses a JSON number (or numeric string) as `u64`.
fn NumberOf(Value:&Value) -> Option<u64> {
	Value
		.as_u64()
		.or_else(|| Value.as_i64().map(|Number| Number.max(0) as u64))
		.or_else(|| {
			Value
				.as_str()
				.and_then(|Text| Text.parse::<u64>().ok())
		})
}

/// Reads a string array field from a legend object.
fn LegendStrings(Legend:&Value, Key:&str) -> Vec<String> {
	Legend
		.get(Key)
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

/// Builds the process-wide extended legend: canonical names first, then every
/// custom semantic-token type/modifier contributed by any registered provider
/// (providers ordered by handle). Using one global legend keeps every reply's
/// `_legend` and the aggregate `RegistrationMetadata.legend` index-compatible.
fn GlobalExtendedLegend(Environment:&MountainEnvironment) -> Value {
	let Canonical = CanonicalLegend();

	let mut Types = LegendStrings(&Canonical, "tokenTypes");

	let mut Modifiers = LegendStrings(&Canonical, "tokenModifiers");

	let mut Providers:Vec<(u32, ProviderRegistrationDTO)> = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.into_iter()
		.collect();

	Providers.sort_by_key(|(Handle, _)| *Handle);

	for (_, Dto) in Providers {
		if !matches!(
			&Dto.ProviderType,
			ProviderType::Enum::SemanticTokens
				| ProviderType::Enum::DocumentRangeSemanticTokens
		) {
			continue;
		}

		let Some(Legend) = OptionsOf(&Dto).and_then(LegendOf) else {
			continue;
		};

		for Name in LegendStrings(&Legend, "tokenTypes") {
			if !Types
				.iter()
				.any(|Known| Known.as_str() == Name.as_str())
			{
				Types.push(Name);
			}
		}

		for Name in LegendStrings(&Legend, "tokenModifiers") {
			if !Modifiers
				.iter()
				.any(|Known| Known.as_str() == Name.as_str())
			{
				Modifiers.push(Name);
			}
		}
	}

	json!({
		"tokenModifiers": Modifiers,
		"tokenTypes": Types,
	})
}

/// Re-encodes a flat semantic-token `data` array from the provider legend into
/// the extended target legend.
fn RemapTokenData(Data:&[Value], Legend:&Value, Target:&Value) -> Vec<Value> {
	let ProviderTypes = LegendStrings(Legend, "tokenTypes");

	let ProviderModifiers = LegendStrings(Legend, "tokenModifiers");

	let TargetTypes = LegendStrings(Target, "tokenTypes");

	let TargetModifiers = LegendStrings(Target, "tokenModifiers");

	let mut Out = Vec::with_capacity(Data.len());

	let mut Index = 0;

	while Index + 4 < Data.len() {
		let DeltaLine = NumberOf(&Data[Index]);

		let DeltaStart = NumberOf(&Data[Index + 1]);

		let Length = NumberOf(&Data[Index + 2]);

		let TokenType = NumberOf(&Data[Index + 3]);

		let TokenModifiers = NumberOf(&Data[Index + 4]);

		if let (
			Some(DeltaLine),
			Some(DeltaStart),
			Some(Length),
			Some(TokenType),
			Some(TokenModifiers),
		) = (DeltaLine, DeltaStart, Length, TokenType, TokenModifiers)
		{
			let TypeName = ProviderTypes
				.get(TokenType as usize)
				.map(String::as_str)
				.unwrap_or("");

			let CanonicalType = TargetTypes
				.iter()
				.position(|Candidate| Candidate.as_str() == TypeName)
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
					.position(|Candidate| {
						Candidate.as_str() == Name.as_str()
					})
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

/// Re-encodes a semantic-token reply to the extended legend and adds
/// `_legend`.
pub(crate) fn NormalizeSemanticTokenReply(
	Environment:&MountainEnvironment,

	Handle:Option<u32>,

	Reply:Value,
) -> Value {
	let Legend = Handle
		.and_then(|Handle| {
			Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.GetProvider(Handle)
		})
		.and_then(|Dto| OptionsOf(&Dto).and_then(LegendOf));

	let Global = GlobalExtendedLegend(Environment);

	let mut Reply = Reply;

	if let Some(Object) = Reply.as_object_mut() {
		if let Some(Legend) = Legend.as_ref() {
			if let Some(Data) = Object.get("data").and_then(Value::as_array) {
				let Remapped = RemapTokenData(Data, Legend, &Global);

				Object.insert("data".to_string(), Value::Array(Remapped));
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
								Value::Array(RemapTokenData(Data, Legend, &Global)),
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

/// Builds the aggregated registration metadata exposed to Sky.
pub(crate) fn RegistrationMetadata(Environment:&MountainEnvironment) -> Value {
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
		let ProviderTypeJson = serde_json::to_value(&Dto.ProviderType)
			.unwrap_or(Value::Null);

		let mut Entry = json!({
			"handle": Handle,
			"providerType": ProviderTypeJson,
			"selector": Dto.Selector.clone(),
		});

		if let Some(Options) = OptionsOf(&Dto) {
			match Dto.ProviderType {
				ProviderType::Enum::SemanticTokens
				| ProviderType::Enum::DocumentRangeSemanticTokens => {
					if let Some(Legend) = LegendOf(Options) {
						if let Some(Object) = Entry.as_object_mut() {
							Object.insert("legend".to_string(), Legend);
						}
					}
				},

				ProviderType::Enum::Completion => {
					let Triggers = TriggerCharactersOf(Options);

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
					let (Triggers, Retriggers) = SignatureMetadataOf(Options);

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
					let Triggers = TriggerCharactersOf(Options);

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
					if let Some(Metadata) = MetadataObjectOf(Options) {
						let Mimes = StringsOf(Metadata.get("dropMimeTypes"));

						let Kinds = StringsOf(
							Metadata
								.get("providedDropKinds")
								.or_else(|| Metadata.get("providedDropEditKinds")),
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
					if let Some(Metadata) = MetadataObjectOf(Options) {
						let PasteMimes = StringsOf(Metadata.get("pasteMimeTypes"));

						let CopyMimes = StringsOf(Metadata.get("copyMimeTypes"));

						let Kinds = StringsOf(
							Metadata.get("providedPasteEditKinds"),
						);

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
					if let Some(Metadata) = MetadataObjectOf(Options) {
						let Kinds = StringsOf(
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
		"legend": GlobalExtendedLegend(Environment),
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
